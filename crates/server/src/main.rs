//! artifact-shelf の server を起こす binary（`artifact-shelf-server`）。release の image（Containerfile）に /artifact-shelf-server の名で入る。
//! 手で動かして見るのにも使う（本物の binary を起こす試験は tests/server.rs など）。
//!
//! - `ARTIFACT_SHELF_DB`（既定 `/data/pages.db`）を開き、`ARTIFACT_SHELF_LISTEN`（既定 `0.0.0.0:8080`）で待ち受ける。
//! - castlist の設定（`ARTIFACT_SHELF_CASTLIST_URL`）の形が違う時は、記録の置き場も DB も作らずに、
//!   stderr に訳を書いて 1 で終わる。
//! - 記録の置き場は DB の隣の `logs/`（[`artifact_shelf_server::runlog`]）。起きたら初めに、前の回の終わり方の行（`previous: …`）を出す。
//! - 止める合図（SIGTERM・SIGINT）で新しい問い合わせを断り、新着の知らせの流れを閉じ、走っている物を終えてから閉じる
//!   （待つのは [`SHUTDOWN_WAIT`] まで）。
//! - 古い画像を縮める（[`artifact_shelf_server::shrink`]。設定は `ARTIFACT_SHELF_SHRINK` など）。形の違う設定は、castlist の設定と
//!   同じく、記録の置き場も DB も作らずに断る。
//! - `artifact-shelf-server shrink …`: 縮めの子（server が自分で起こす。[`artifact_shelf_server::squeeze::child_main`]）。
//! - `artifact-shelf-server unshrink <バックアップ>`: `ARTIFACT_SHELF_DB` の DB の縮めた画像を、縮める前のバックアップの中身に
//!   書き戻す（[`Db::unshrink_from`]。戻す先の DB が無ければ作らずに 1 で終わる。DB は取引で守られるが、Apple Container では volume を 2 つの container に同時に付けられないので、server を止めて打つ。docs の run.md）。
use std::future::IntoFuture;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use artifact_shelf_server::castlist::Castlist;
use artifact_shelf_server::db::Db;
use artifact_shelf_server::runlog::{self, RunLog};
use artifact_shelf_server::shrink::Settings;
use artifact_shelf_server::{BACKUP_TIMEOUT, Config, REQUEST_TIMEOUT, app_with, squeeze};
use tokio::signal::unix::{SignalKind, signal};
use tokio_util::sync::CancellationToken;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => {}
        // 縮めの子は tokio を使わない（runtime を作らずに、すぐ縮める）。
        Some("shrink") => return squeeze::child_main(&args[1..]),
        Some("unshrink") if args.len() == 2 => {
            return runtime().block_on(unshrink(Path::new(&args[1])));
        }
        Some(_) => {
            eprintln!("{}", artifact_shelf_server::usage());
            return ExitCode::from(2);
        }
    }
    runtime().block_on(run())
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio の runtime を作る")
}

/// 起きて受ける。
async fn run() -> ExitCode {
    let path = PathBuf::from(env_or("ARTIFACT_SHELF_DB", "/data/pages.db"));
    // 形の違う castlist の設定は、記録の置き場も DB も作らずに断る（castlist の URL が無ければ、付随する id だけを残す）。
    let castlist = match Castlist::from_env() {
        Ok(castlist) => castlist,
        Err(e) => {
            eprintln!("artifact-shelf: {e}");
            return ExitCode::FAILURE;
        }
    };
    // 縮めの設定も同じ。縮めの子は自分の binary。
    let shrink = match std::env::current_exe()
        .map_err(|e| format!("current_exe: {e}"))
        .and_then(|program| Settings::from_env(program, |name| std::env::var(name).ok()))
    {
        Ok(shrink) => shrink,
        Err(e) => {
            eprintln!("artifact-shelf: {e}");
            return ExitCode::FAILURE;
        }
    };
    // 記録の置き場は DB の隣の logs/。DB を開く前に用意する（開けなかった訳も残すため）。
    let log = RunLog::beside(&path);
    runlog::init(&log);
    let previous = log.previous();
    log.start(env!("CARGO_PKG_VERSION"));
    log.hook_panics();
    tracing::info!("{previous}");

    match serve(&path, castlist, shrink, &log).await {
        Ok(()) => {
            log.stopped();
            tracing::info!("artifact-shelf stopped");
            ExitCode::SUCCESS
        }
        Err(e) => {
            // 誤りで終わった印を残す。残さないと、次の起動で SIGKILL と見分けられない。
            log.failed(&e.to_string());
            tracing::error!("artifact-shelf: {e}");
            ExitCode::FAILURE
        }
    }
}

/// 起きて、止める合図まで受け続ける。
async fn serve(
    path: &Path,
    castlist: Option<Castlist>,
    shrink: Settings,
    log: &RunLog,
) -> Result<(), Box<dyn std::error::Error>> {
    let listen = env_or("ARTIFACT_SHELF_LISTEN", "0.0.0.0:8080");
    // container の中では PID 1 になる。PID 1 は、受け口を作らないと止める合図を無視する。
    // 合図が来たら新しい問い合わせを断り、新着の知らせの流れを閉じ（閉じないと、聞き手が切るまで待ち続ける）、
    // 走っている物を終えてから閉じる。
    // 受け口は、DB を開く前に作る。起きた行を見てから合図を送る物（試験など）が、受け口の無い間に合図を送ると、
    // 合図の既定のとおり、記録を書かずに殺される（t-x36a の Linux の測りで 1800 回中 25 回）。行を待たずに送る物
    // （container を止める命令など）の、DB を開く間・待ち受ける間に来た合図は、待ち受けた後に受けて、すぐ閉じる
    // （受け口の無い間に来ると、PID 1 では無視されて SIGKILL まで待つ。t-q4kd）。
    // serve に入る前（runtime と記録の置き場を用意する間）に来た合図は、まだ受けない。
    let mut term = signal(SignalKind::terminate())?;
    let mut int = signal(SignalKind::interrupt())?;
    // 開けない時（移行に落ちた・外のキーの崩れた行がある）は、訳を出して起きない。
    let db = Arc::new(Db::open(path).await?);
    let listener = tokio::net::TcpListener::bind(&listen).await?;
    // 待ち受けた所を出す（port を 0 にして空いた port を取らせた時も、取れた port が読める）。
    tracing::info!(
        "artifact-shelf {} listen={} db={}{}{}",
        env!("CARGO_PKG_VERSION"),
        listener.local_addr()?,
        path.display(),
        if shrink.enabled {
            format!(
                " shrink=on threshold={}MiB quality={} days={}",
                shrink.threshold / (1024 * 1024),
                shrink.quality,
                shrink.age.as_secs() / 86_400
            )
        } else {
            " shrink=off".to_owned()
        },
        castlist
            .as_ref()
            .map_or(String::new(), |c| format!(" castlist={}", c.api()))
    );
    tokio::spawn(runlog::keep_alive(log.clone()));

    let closing = CancellationToken::new();
    let config = Config {
        timeout: REQUEST_TIMEOUT,
        backup_timeout: BACKUP_TIMEOUT,
        castlist,
        runlog: Some(log.clone()),
        closing: closing.clone(),
        shrink,
    };
    let signalled = log.clone();
    let stopping = closing.clone();
    let serving = axum::serve(listener, app_with(db.clone(), config))
        .with_graceful_shutdown(async move {
            let name = tokio::select! {
                _ = term.recv() => "SIGTERM",
                _ = int.recv() => "SIGINT",
            };
            // 合図を受けた時に 1 行。走っている物を待つ間に切られても、合図を受けたことは残る。
            // 閉じ終えた印（stopped）は、呼んだ側が書く。
            signalled.signal(name);
            tracing::info!("signal {name}");
            closing.cancel();
        })
        .into_future();
    // 合図の後、走っている物を待つのは SHUTDOWN_WAIT まで（受け口を作ったので、2 度目の合図でも終わらない。
    // 遅い送り手・切らない client が居ても、container を止める命令の SIGKILL より前に、DB を閉じて印を残して終わる）。
    let served = tokio::select! {
        served = serving => served,
        () = async {
            stopping.cancelled().await;
            tokio::time::sleep(SHUTDOWN_WAIT).await;
        } => {
            tracing::warn!("stop wait exceeded wait={}s", SHUTDOWN_WAIT.as_secs());
            Ok(())
        }
    };
    // 受けるのに落ちた時も、DB は閉じてから訳を返す（WAL を畳む）。
    db.close().await;
    Ok(served?)
}

/// 止める合図の後、走っている問い合わせを待つ長さ。問い合わせの時間切れ（5 秒）と、container を止める命令が SIGKILL を
/// 送るまでの待ちより短くする。`/api/backup` の時間切れ（120 秒）は別: バックアップを作っている間は、DB を閉じるのを
/// 作り終えるまで待つ（docs の api.md の止め方）。
const SHUTDOWN_WAIT: Duration = Duration::from_secs(3);

/// 縮めた画像を、縮める前のバックアップの中身に書き戻す。戻した数と、バックアップに元の無かった数を stdout に 1 行で出す。
async fn unshrink(backup: &Path) -> ExitCode {
    if !backup.is_file() {
        eprintln!("artifact-shelf: no such backup: {}", backup.display());
        return ExitCode::FAILURE;
    }
    let path = PathBuf::from(env_or("ARTIFACT_SHELF_DB", "/data/pages.db"));
    // 戻す先は在る DB だけ（`Db::open` は無ければ作るので、volume の名か ARTIFACT_SHELF_DB を誤ると、空の DB を作って
    // 「戻す物は無かった」と 0 で終わってしまう）。
    if !path.is_file() {
        eprintln!("artifact-shelf: no such db: {}", path.display());
        return ExitCode::FAILURE;
    }
    let db = match Db::open(&path).await {
        Ok(db) => db,
        Err(e) => {
            eprintln!("artifact-shelf: {e}");
            return ExitCode::FAILURE;
        }
    };
    let done = db.unshrink_from(backup).await;
    db.close().await;
    match done {
        Ok((restored, missing)) => {
            println!("unshrink restored={restored} missing={missing}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("artifact-shelf: unshrink: {e}");
            ExitCode::FAILURE
        }
    }
}

fn env_or(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.to_owned())
}
