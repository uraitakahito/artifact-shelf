//! 置いて日のたった画像（png・jpg）を、置き場が WebP に縮める（2.3.0。t-qka5 の plan-2）。
//!
//! - きっかけ: ページか file を置いた後（[`Shrinker::poke`]）と、起きた時。縮めの候補（縮めていない・飛ばしていない png・jpg で、
//!   置いて [`Settings::age`] を過ぎた物）の大きさの合計を引く（索引だけで引ける。引くのは [`Settings::check_every`] に 1 度まで）。
//!   合計が [`Settings::threshold`] を越えていれば縮めを始め、候補が 0 になるまで、[`Settings::gap`] を空けて回を続ける。
//! - 1 回: 古い順に [`Settings::batch`] 件まで、1 件ずつ。[`Settings::run_limit`] を過ぎたら、その件を終えて回を止める
//!   （どの回も 1 件は進める）。
//! - 1 件: 元を読む接続で読み、縮める計算だけを子（自分の binary を `shrink` の役で起こした別の process。[`crate::squeeze`]）に
//!   させる。元の byte を子の stdin に渡し、縮めた byte を stdout で受け取る（子は DB を開かない）。大きな画像の memory の山を
//!   server の外に置き、memory が尽きても落ちるのは子にする。縮めた物が元より小さければ、書く接続の短い取引で差し替える
//!   （元の SHA-256 が合う時だけ。[`Db::swap_shrunk`]）。
//! - 縮めない物（画素が多すぎる・動く png・縮めても小さくならない・子が 2 度落ちた）は、訳を残して二度と見ない。
//! - 回の結果は記録（`/api/logs`）に 1 行と、読む道 `GET /api/shrink`（[`Shrinker::status`]）に残す。
use std::collections::HashSet;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};
use time::OffsetDateTime;
use tokio::io::AsyncWriteExt;
use tokio::sync::Notify;
use tokio_util::sync::CancellationToken;

use crate::db::{Db, ShrinkCandidate, WriteError, stamp};
use crate::squeeze::{ANIMATED, LARGE, SKIP_EXIT};

/// 縮めずに二度と見ない訳: 縮めても元より小さくならない。
pub const BIGGER: &str = "bigger";
/// 縮めずに二度と見ない訳: 子が 2 度落ちた。
pub const FAILED: &str = "failed";

/// 縮めの設定。既定は plan-2 の決め（HUMAN の決め: 量の線・14 日・WebP の質 60。DevOps の線: 1 回 100 件・30 秒・10 分の間）。
#[derive(Clone, Debug)]
pub struct Settings {
    /// 縮めるか（`ARTIFACT_SHELF_SHRINK=off` で止める。止めても、読む道は候補の数を答える）。
    pub enabled: bool,
    /// 縮めの子として起こす binary（ふつうは自分）。
    pub program: PathBuf,
    /// 候補の大きさの合計がこれを越えたら始める（byte）。
    pub threshold: i64,
    /// WebP の質（0〜100）。
    pub quality: u8,
    /// 置いてからこれを過ぎた物を候補にする。
    pub age: Duration,
    /// 1 回で縮める件数の上限。
    pub batch: i64,
    /// 1 回の長さの上限（過ぎたら、その件を終えて止める）。
    pub run_limit: Duration,
    /// 回と回の間。
    pub gap: Duration,
    /// 候補の合計を引くのは、これに 1 度まで。
    pub check_every: Duration,
    /// これより画素の多い画像は縮めない。
    pub max_pixels: u64,
    /// 子 1 つを待つ上限（過ぎたら子を止め、落ちたとみなす）。
    pub item_limit: Duration,
}

/// 1 MiB。
const MIB: i64 = 1024 * 1024;
/// 1 日。
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

impl Settings {
    /// 縮めない設定（[`crate::Config`] の既定。読む道は候補の数を、既定の日数で答える）。
    pub fn off() -> Self {
        Self {
            enabled: false,
            ..Self::new(PathBuf::new())
        }
    }

    /// 既定の設定。子は `program`。
    pub fn new(program: PathBuf) -> Self {
        Self {
            enabled: true,
            program,
            threshold: 50 * MIB,
            quality: 60,
            age: 14 * DAY,
            batch: 100,
            run_limit: Duration::from_secs(30),
            gap: Duration::from_secs(10 * 60),
            check_every: Duration::from_secs(60),
            max_pixels: 16_000_000,
            item_limit: Duration::from_secs(60),
        }
    }

    /// 環境変数で既定を替える: `ARTIFACT_SHELF_SHRINK`（`on`・`off`）・`ARTIFACT_SHELF_SHRINK_THRESHOLD_MIB`（1 以上）・
    /// `ARTIFACT_SHELF_SHRINK_QUALITY`（1〜100）・`ARTIFACT_SHELF_SHRINK_DAYS`（1 以上）。形が違えば、その訳。
    pub fn from_env(
        program: PathBuf,
        get: impl Fn(&str) -> Option<String>,
    ) -> Result<Self, String> {
        let mut settings = Self::new(program);
        if let Some(v) = get("ARTIFACT_SHELF_SHRINK") {
            settings.enabled = match v.as_str() {
                "on" => true,
                "off" => false,
                _ => return Err(format!("ARTIFACT_SHELF_SHRINK は on か off: {v}")),
            };
        }
        let number = |name: &str, min: u64, max: u64| -> Result<Option<u64>, String> {
            get(name)
                .map(|v| {
                    v.parse::<u64>()
                        .ok()
                        .filter(|n| (min..=max).contains(n))
                        .ok_or_else(|| format!("{name} は {min}〜{max} の数: {v}"))
                })
                .transpose()
        };
        if let Some(n) = number("ARTIFACT_SHELF_SHRINK_THRESHOLD_MIB", 1, 1 << 20)? {
            settings.threshold = n as i64 * MIB;
        }
        if let Some(n) = number("ARTIFACT_SHELF_SHRINK_QUALITY", 1, 100)? {
            settings.quality = n as u8;
        }
        if let Some(n) = number("ARTIFACT_SHELF_SHRINK_DAYS", 1, 3650)? {
            settings.age = n as u32 * DAY;
        }
        Ok(settings)
    }
}

/// 終えた回 1 つの結果。
#[derive(Clone, Debug, Default)]
pub struct Run {
    pub started_at: String,
    pub finished_at: String,
    /// 縮めて差し替えた件数と、減った byte の数。
    pub shrunk: i64,
    pub saved: i64,
    /// 縮めずに訳を残した件数。
    pub skipped: i64,
    /// 子が落ちた件数（1 度目は次の回で試し直す）。
    pub failed: i64,
    /// 候補を見終える前に止めた訳（`time-limit`・`closing`・DB の誤り）。
    pub stopped: Option<String>,
}

/// 読む道に返す今の様子。
#[derive(Clone, Debug)]
pub struct Status {
    pub enabled: bool,
    pub running: bool,
    pub threshold: i64,
    pub quality: u8,
    pub age_days: u64,
    /// 今の候補の件数と大きさの合計。
    pub pending: (i64, i64),
    /// 縮めた物の数・減った大きさ・いちばん新しく縮めた時刻（DB から。起こし直しても残る）。
    pub totals: crate::db::ShrinkTotals,
    /// 起きてから終えた、いちばん新しい回。
    pub last_run: Option<Run>,
}

/// 縮めの番。複製しても同じ物を指す。
#[derive(Clone)]
pub struct Shrinker {
    inner: Arc<Inner>,
}

struct Inner {
    db: Arc<Db>,
    settings: Settings,
    wake: Notify,
    closing: CancellationToken,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    running: bool,
    last_check: Option<Instant>,
    last_run: Option<Run>,
}

impl Shrinker {
    /// 縮めの番を作る。縮める設定なら、裏の task を起こし、起きた時に 1 度合計を見る。`closing` が付いたら止まる
    /// （走っている子は止める。差し替えの取引は短いので、途中で切らない）。
    pub fn start(db: Arc<Db>, settings: Settings, closing: CancellationToken) -> Self {
        let enabled = settings.enabled;
        let inner = Arc::new(Inner {
            db,
            settings,
            wake: Notify::new(),
            closing,
            state: Mutex::new(State::default()),
        });
        if enabled {
            tokio::spawn(run_loop(inner.clone()));
            inner.wake.notify_one();
        }
        Self { inner }
    }

    /// ページか file を置いた後に呼ぶ。待たない（合計を引くかは、裏の task が決める）。
    pub fn poke(&self) {
        if self.inner.settings.enabled {
            self.inner.wake.notify_one();
        }
    }

    /// 今の様子（候補の合計と縮めた物の数は、読む接続で引く）。
    pub async fn status(&self) -> Result<Status, sqlx::Error> {
        let s = &self.inner.settings;
        let pending = self.inner.db.shrink_pending(&cutoff(s.age)).await?;
        let totals = self.inner.db.shrink_totals().await?;
        let state = self.inner.state.lock().unwrap();
        Ok(Status {
            enabled: s.enabled,
            running: state.running,
            threshold: s.threshold,
            quality: s.quality,
            age_days: s.age.as_secs() / DAY.as_secs(),
            pending,
            totals,
            last_run: state.last_run.clone(),
        })
    }
}

/// 置いた時刻がこれより前なら候補（今から `age` 前の、DB の時刻の字）。
fn cutoff(age: Duration) -> String {
    stamp(OffsetDateTime::now_utc() - age)
}

/// 裏の task: 起こされるたびに（1 分に 1 度まで）合計を引き、線を越えていれば、候補が 0 になるまで回を続ける。
async fn run_loop(inner: Arc<Inner>) {
    let s = &inner.settings;
    // 1 度落ちた file（次の回で 1 度だけ試し直す）。
    let mut failed_once = HashSet::new();
    loop {
        tokio::select! {
            () = inner.wake.notified() => {}
            () = inner.closing.cancelled() => return,
        }
        {
            let mut state = inner.state.lock().unwrap();
            if state
                .last_check
                .is_some_and(|t| t.elapsed() < s.check_every)
            {
                continue;
            }
            state.last_check = Some(Instant::now());
        }
        let (count, bytes) = match inner.db.shrink_pending(&cutoff(s.age)).await {
            Ok(pending) => pending,
            Err(e) => {
                tracing::warn!("shrink check failed: {e}");
                continue;
            }
        };
        if bytes <= s.threshold {
            continue;
        }
        tracing::info!(
            "shrink start pending={count} bytes={bytes} threshold={}",
            s.threshold
        );
        loop {
            let run = run_once(&inner, &mut failed_once).await;
            // 長さの上限と止める合図のほか（DB の誤り・子を起こせない）で止めた回か。
            let stopped_by_fault = run
                .stopped
                .as_deref()
                .is_some_and(|r| r != "time-limit" && r != "closing");
            inner.state.lock().unwrap().last_run = Some(run);
            if inner.closing.is_cancelled() {
                return;
            }
            let left = match inner.db.shrink_pending(&cutoff(s.age)).await {
                Ok((left, _)) => left,
                Err(e) => {
                    tracing::warn!("shrink check failed: {e}");
                    break;
                }
            };
            if left == 0 {
                tracing::info!("shrink done");
                break;
            }
            if stopped_by_fault {
                // DB の誤り・子を起こせない時は、続けずに次のきっかけを待つ（同じ誤りを 10 分おきに繰り返さない）。
                break;
            }
            tokio::select! {
                () = tokio::time::sleep(s.gap) => {}
                () = inner.closing.cancelled() => return,
            }
        }
    }
}

/// 1 件の結び。
enum Done {
    Shrunk(i64),
    Skipped,
    /// 読む・替える間に、消された・替わった（数えない）。
    Gone,
}

/// 1 件の落ち。
enum Fail {
    /// 子が落ちた・時間を過ぎた（その file のせい。次の回で 1 度だけ試し直す）。
    Child(String),
    /// DB に読めない・書けない、子を起こせない・待てない（file のせいでない。印を付けずに回を止める）。
    Stop(String),
}

impl From<sqlx::Error> for Fail {
    fn from(e: sqlx::Error) -> Self {
        Fail::Stop(format!("db: {e}"))
    }
}

impl From<WriteError> for Fail {
    fn from(e: WriteError) -> Self {
        match e {
            WriteError::Busy => Fail::Stop("db: busy".to_owned()),
            WriteError::Taken => Fail::Stop("db: taken".to_owned()),
            WriteError::Db(e) => e.into(),
        }
    }
}

/// 1 回: 古い順に `batch` 件まで、1 件ずつ縮める。
async fn run_once(inner: &Inner, failed_once: &mut HashSet<i64>) -> Run {
    let s = &inner.settings;
    let began = Instant::now();
    inner.state.lock().unwrap().running = true;
    let mut run = Run {
        started_at: crate::db::now(),
        ..Run::default()
    };
    match inner.db.shrink_candidates(&cutoff(s.age), s.batch).await {
        Ok(candidates) => {
            let mut candidates = candidates.into_iter().peekable();
            while let Some(c) = candidates.next() {
                if inner.closing.is_cancelled() {
                    run.stopped = Some("closing".to_owned());
                    break;
                }
                match one(inner, &c).await {
                    Ok(Done::Shrunk(saved)) => {
                        run.shrunk += 1;
                        run.saved += saved;
                    }
                    Ok(Done::Skipped) => run.skipped += 1,
                    Ok(Done::Gone) => {}
                    Err(Fail::Child(reason)) => {
                        run.failed += 1;
                        tracing::warn!("shrink failed id={} {reason}", c.id);
                        if !failed_once.insert(c.id) {
                            if let Err(e) = inner.db.skip_shrink(c.id, &c.sha256, FAILED).await {
                                run.stopped = Some(Fail::from(e).into_reason());
                                break;
                            }
                            failed_once.remove(&c.id);
                        }
                    }
                    Err(Fail::Stop(reason)) => {
                        run.stopped = Some(reason);
                        break;
                    }
                }
                // 長さの上限は、件を終えてから見る（どの回も 1 件は進めるので、上限が短くても回が空回りしない）。
                if began.elapsed() >= s.run_limit && candidates.peek().is_some() {
                    run.stopped = Some("time-limit".to_owned());
                    break;
                }
            }
        }
        Err(e) => run.stopped = Some(Fail::from(e).into_reason()),
    }
    run.finished_at = crate::db::now();
    inner.state.lock().unwrap().running = false;
    tracing::info!(
        "shrink run shrunk={} saved={} skipped={} failed={} seconds={:.1}{}",
        run.shrunk,
        run.saved,
        run.skipped,
        run.failed,
        began.elapsed().as_secs_f64(),
        run.stopped
            .as_deref()
            .map_or(String::new(), |r| format!(" stopped={r}"))
    );
    run
}

impl Fail {
    fn into_reason(self) -> String {
        match self {
            Fail::Child(r) | Fail::Stop(r) => r,
        }
    }
}

/// 1 件を縮める。
async fn one(inner: &Inner, c: &ShrinkCandidate) -> Result<Done, Fail> {
    let s = &inner.settings;
    let Some(body) = inner.db.shrink_body(c.id, &c.sha256).await? else {
        return Ok(Done::Gone);
    };
    let original = body.len();
    let reason = match child(s, body).await? {
        Squeezed::Webp(webp) if webp.len() < original => {
            let sha256: String = Sha256::digest(&webp)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            return Ok(
                if inner
                    .db
                    .swap_shrunk(c.id, &c.sha256, &webp, &sha256)
                    .await?
                {
                    Done::Shrunk((original - webp.len()) as i64)
                } else {
                    Done::Gone
                },
            );
        }
        Squeezed::Webp(_) => BIGGER,
        Squeezed::Skip(reason) => reason,
    };
    Ok(if inner.db.skip_shrink(c.id, &c.sha256, reason).await? {
        Done::Skipped
    } else {
        Done::Gone
    })
}

/// 子の答え。
enum Squeezed {
    Webp(Vec<u8>),
    Skip(&'static str),
}

/// 子を起こし、元の byte を渡して、縮めた byte を受け取る。`item_limit` を過ぎたら子を止めて落ちとする。
async fn child(s: &Settings, body: Vec<u8>) -> Result<Squeezed, Fail> {
    let mut child = tokio::process::Command::new(&s.program)
        .args([
            "shrink",
            "--quality",
            &s.quality.to_string(),
            "--max-pixels",
            &s.max_pixels.to_string(),
        ])
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| Fail::Stop(format!("spawn: {e}")))?;
    let mut stdin = child.stdin.take().expect("stdin は piped");
    // 渡すのと受けるのを並べる（大きな画像で、子の stdout が詰まって stdin を読まなくなるのを避ける）。
    let feed = tokio::spawn(async move {
        // 子が先に終われば（読めない画像）、書けずに終わる。結びは子の終わり方で見る。
        let _ = stdin.write_all(&body).await;
    });
    let out = tokio::time::timeout(s.item_limit, child.wait_with_output()).await;
    feed.abort();
    let out = match out {
        Ok(Ok(out)) => out,
        Ok(Err(e)) => return Err(Fail::Stop(format!("wait: {e}"))),
        Err(_) => {
            return Err(Fail::Child(format!("timeout {}s", s.item_limit.as_secs())));
        }
    };
    let said = String::from_utf8_lossy(&out.stderr).trim().to_owned();
    if out.status.success() {
        return Ok(Squeezed::Webp(out.stdout));
    }
    if out.status.code() == Some(i32::from(SKIP_EXIT)) {
        match said.as_str() {
            LARGE => return Ok(Squeezed::Skip(LARGE)),
            ANIMATED => return Ok(Squeezed::Skip(ANIMATED)),
            _ => {}
        }
    }
    Err(Fail::Child(format!("{}: {said}", out.status)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_take_the_environment() {
        let env = |pairs: &'static [(&'static str, &'static str)]| {
            move |name: &str| {
                pairs
                    .iter()
                    .find(|(n, _)| *n == name)
                    .map(|(_, v)| (*v).to_owned())
            }
        };
        let s = Settings::from_env(PathBuf::from("x"), env(&[])).unwrap();
        assert!(s.enabled);
        assert_eq!((s.threshold, s.quality, s.age), (50 * MIB, 60, 14 * DAY));
        let s = Settings::from_env(
            PathBuf::from("x"),
            env(&[
                ("ARTIFACT_SHELF_SHRINK", "off"),
                ("ARTIFACT_SHELF_SHRINK_THRESHOLD_MIB", "10"),
                ("ARTIFACT_SHELF_SHRINK_QUALITY", "70"),
                ("ARTIFACT_SHELF_SHRINK_DAYS", "7"),
            ]),
        )
        .unwrap();
        assert!(!s.enabled);
        assert_eq!((s.threshold, s.quality, s.age), (10 * MIB, 70, 7 * DAY));
        for bad in [
            &[("ARTIFACT_SHELF_SHRINK", "no")][..],
            &[("ARTIFACT_SHELF_SHRINK_QUALITY", "0")],
            &[("ARTIFACT_SHELF_SHRINK_QUALITY", "101")],
            &[("ARTIFACT_SHELF_SHRINK_DAYS", "x")],
            &[("ARTIFACT_SHELF_SHRINK_THRESHOLD_MIB", "0")],
        ] {
            let e = Settings::from_env(PathBuf::from("x"), env(bad)).unwrap_err();
            assert!(e.contains(bad[0].0), "{e}");
        }
    }
}
