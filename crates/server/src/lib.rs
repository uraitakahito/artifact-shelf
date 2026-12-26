//! artifact-shelf の server。
//!
//! 定義（model/）から作った骨（crates/artifact-shelf-sdk/）に処理（handler）を入れ、守りの層（[`guard`]）を前に掛ける。
//! 手の道（Smithy の定義の外）のページの本文（[`pages::show`]）と file の中身（[`files::show`]）と新着の知らせ
//! （[`events::stream`]）と backup・logs（[`hand`]）は、同じ Router に並べる。画面は無い（2.0.0 で外した。画面は lightboard が持つ）。
//! 起こす binary（src/main.rs）は、記録の file（[`runlog`]）を DB の隣の `logs/` に残す。
//! 操作: 置く（[`pages`]）・探す（[`list`]。SQL は [`search`]）・返事とレビューの印（[`marks`]）・消す（[`remove`]）・
//! file を置く・探す・消す（[`files`]）・古い画像を縮める（[`shrink`]。縮める計算は子の process の [`squeeze`]）。
//! 形の決まりは docs/src/api.md。
pub mod castlist;
pub mod db;
mod errors;
mod events;
mod facets;
mod files;
mod generated;
mod guard;
mod hand;
pub mod i18n;
mod legacy;
mod list;
mod marks;
mod pages;
mod record;
mod remove;
pub mod runlog;
pub mod search;
pub mod shrink;
pub mod squeeze;
mod text;
mod token;

use std::sync::Arc;
use std::time::Duration;

use artifact_shelf_sdk::error::GetHealthError;
use artifact_shelf_sdk::output::GetHealthOutput;
use artifact_shelf_sdk::{ArtifactShelf, ArtifactShelfConfig};
use axum::Router;
use axum::middleware;
use axum::routing::get;
use tokio_util::sync::CancellationToken;
use tower_http::trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer};
use tracing::Level;

use crate::db::Db;
use crate::events::Events;
use crate::generated::Generated;
use crate::legacy::Legacy;
use crate::shrink::Shrinker;

/// 1 つの問い合わせにかけてよい長さ。過ぎれば 503 `Unavailable` で返す（castlist と同じ）。
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);

/// `GET /api/backup` にかけてよい長さ（答えの頭まで。DB をまるごと写し終えるまで）。ほかの道の [`REQUEST_TIMEOUT`] とは別に数える。
/// DB の大きさに比べて長く取る（2026-12-26 に 776 MB の DB を写すのに 3.2〜5.3 秒かかり、5 秒で切られて 503 になった。t-qka5）。
pub const BACKUP_TIMEOUT: Duration = Duration::from_secs(120);

/// 本文の上限（ページも file も）。超えれば守りの層が 413 `PayloadTooLarge`（[`guard::limit`]）。
pub const MAX_BODY: usize = 16 * 1024 * 1024;

/// 守りの層の設定。
#[derive(Clone)]
pub struct Config {
    /// 1 つの問い合わせにかけてよい長さ（既定は [`REQUEST_TIMEOUT`]。試験は短くする）。
    pub timeout: Duration,
    /// `GET /api/backup` にかけてよい長さ（既定は [`BACKUP_TIMEOUT`]。試験は短くする）。
    pub backup_timeout: Duration,
    /// 送り手を聞く castlist（[`castlist::Castlist::from_env`]）。無ければ聞かずに、付随する id だけを残す。
    pub castlist: Option<castlist::Castlist>,
    /// 記録の置き場。あれば、残した記録を読む道 `GET /api/logs` が答える（無ければ 404 `NotFound`）。
    pub runlog: Option<runlog::RunLog>,
    /// 止める合図を受けた印（binary が付ける）。付いたら、新着の知らせの流れを閉じ、縮めを止める。
    pub closing: CancellationToken,
    /// 古い画像を縮める設定（[`shrink::Settings`]）。既定は縮めない（試験のため。binary は環境変数から作り、既定で縮める）。
    pub shrink: shrink::Settings,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            timeout: REQUEST_TIMEOUT,
            backup_timeout: BACKUP_TIMEOUT,
            castlist: None,
            runlog: None,
            closing: CancellationToken::new(),
            shrink: shrink::Settings::off(),
        }
    }
}

/// 動かす Router。
pub fn app(db: Arc<Db>) -> Router {
    app_with(db, Config::default())
}

/// 動かす Router。DB は、どの handler も同じ物を使う。
pub fn app_with(db: Arc<Db>, config: Config) -> Router {
    // 新着の知らせ。置く・返事・印の handler が送り、`GET /api/events` が流す。
    let events = Events::new(config.closing.clone());
    // 送り手の古い名で来た要求の数（`/healthz` が答える）。
    let legacy = Legacy::default();
    // 古い画像を縮める番。置く handler が済んだ後に起こす（待たない）。
    let shrinker = Shrinker::start(db.clone(), config.shrink.clone(), config.closing.clone());
    let generated = ArtifactShelf::builder(ArtifactShelfConfig::builder().build())
        .get_health({
            let legacy = legacy.clone();
            move |input| get_health(legacy.clone(), input)
        })
        .create_page({
            let db = db.clone();
            let castlist = config.castlist.clone();
            let legacy = legacy.clone();
            let events = events.clone();
            let shrinker = shrinker.clone();
            move |input, host| {
                poke_after(
                    shrinker.clone(),
                    pages::create_page(
                        db.clone(),
                        castlist.clone(),
                        legacy.clone(),
                        events.clone(),
                        input,
                        host,
                    ),
                )
            }
        })
        .list_pages({
            let db = db.clone();
            let legacy = legacy.clone();
            move |input| list::list_pages(db.clone(), legacy.clone(), input)
        })
        .set_reply_state({
            let db = db.clone();
            let events = events.clone();
            move |input| marks::set_reply_state(db.clone(), events.clone(), input)
        })
        .add_review_marks({
            let db = db.clone();
            let events = events.clone();
            move |input| marks::add_review_marks(db.clone(), events.clone(), input)
        })
        .delete_pages({
            let db = db.clone();
            move |input| remove::delete_pages(db.clone(), input)
        })
        .create_file({
            let db = db.clone();
            let castlist = config.castlist.clone();
            let legacy = legacy.clone();
            let events = events.clone();
            let shrinker = shrinker.clone();
            move |input, host| {
                poke_after(
                    shrinker.clone(),
                    files::create_file(
                        db.clone(),
                        castlist.clone(),
                        legacy.clone(),
                        events.clone(),
                        input,
                        host,
                    ),
                )
            }
        })
        .list_files({
            let db = db.clone();
            let legacy = legacy.clone();
            move |input| files::list_files(db.clone(), legacy.clone(), input)
        })
        .delete_files({
            let db = db.clone();
            move |input| files::delete_files(db.clone(), input)
        })
        .get_page_facets({
            let db = db.clone();
            move |input| list::get_page_facets(db.clone(), input)
        })
        .list_reviews({
            let db = db.clone();
            move |input| list::list_reviews(db.clone(), input)
        })
        .get_file_rules(files::get_file_rules)
        .get_shrink_status(move |input| shrink_status(shrinker.clone(), input))
        .build()
        .expect("どの操作にも handler がある");
    let generated = Generated::new(generated);
    Router::new()
        // ページの本文（0.8.x の server と同じ URL）。`project` に `api` は置けないので、`/api/…` は本文の道に入れず、
        // みな生成した層に渡す（名指した道が先に当たる）。
        .route("/{project}/{key}/{file}", get(pages::show))
        // file の中身（0.8.x の server と同じ URL）。段の数がページの本文と違うので、種類 files のページ（`files-1.html`）とぶつからない。
        .route("/{project}/{key}/files/{file}", get(files::show))
        .with_state(db.clone())
        // 新着の知らせ（SSE。名指した道が、生成した層の `/api/…` より先に当たる）。
        .route("/api/events", get(events::stream).with_state(events))
        // backup と logs。
        .merge(hand::routes(db, config.runlog))
        .route_service("/api/{*rest}", generated.clone())
        .fallback_service(generated)
        .layer(middleware::from_fn(guard::limit))
        .layer(middleware::from_fn_with_state(
            guard::Timeouts {
                request: config.timeout,
                backup: config.backup_timeout,
            },
            guard::timeout,
        ))
        .layer(middleware::from_fn(guard::guard))
        // 頼みの言語を決める（守りの層が断る文も、その言語で返す。src/i18n.rs）。
        .layer(middleware::from_fn(i18n::scope))
        // 問い合わせごとの 1 行（記録の file にだけ書く。src/runlog.rs の init）。guard が断った物も残る。
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        // 一番外に置く。guard が断った答えにも付く。
        .layer(middleware::from_fn(guard::stamp))
}

/// 使い方の 1 行（起こす binary が、引数を付けて起こされた時に stderr に出す）。頼みが無いので、環境の言語で出す
/// （[`i18n::from_env`]）。
pub fn usage() -> String {
    let lang = i18n::from_env(|name| std::env::var(name).ok());
    i18n::text_in(lang, "usage", &[])
}

async fn get_health(
    legacy: Legacy,
    _input: artifact_shelf_sdk::input::GetHealthInput,
) -> Result<GetHealthOutput, GetHealthError> {
    Ok(GetHealthOutput {
        status: "ok".to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        // 数は起きてからなので、i64 を超えない。
        legacy_sender_queries: i64::try_from(legacy.count()).unwrap_or(i64::MAX),
    })
}

/// 置く handler を待ち、置けたら縮めの番を起こす（答えは待たせない: 起こすだけで、合計を引くのは裏の task）。
async fn poke_after<T, E>(
    shrinker: Shrinker,
    put: impl Future<Output = Result<T, E>>,
) -> Result<T, E> {
    let done = put.await;
    if done.is_ok() {
        shrinker.poke();
    }
    done
}

/// 縮めの今の様子（`GET /api/shrink`）。
async fn shrink_status(
    shrinker: Shrinker,
    _input: artifact_shelf_sdk::input::GetShrinkStatusInput,
) -> Result<
    artifact_shelf_sdk::output::GetShrinkStatusOutput,
    artifact_shelf_sdk::error::GetShrinkStatusError,
> {
    const OPERATION: &str = "GetShrinkStatus";
    let status = shrinker
        .status()
        .await
        .map_err(|e| errors::Failure::db(OPERATION, e))?;
    let time = |t: &str| datetime(t).map_err(|e| errors::Failure::data(OPERATION, &e));
    let count = |n: i64| i32::try_from(n).unwrap_or(i32::MAX);
    let last_run = status
        .last_run
        .map(|r| {
            Ok::<_, errors::Failure>(artifact_shelf_sdk::model::ShrinkRun {
                started_at: time(&r.started_at)?,
                finished_at: time(&r.finished_at)?,
                shrunk: count(r.shrunk),
                saved_bytes: r.saved,
                skipped: count(r.skipped),
                failed: count(r.failed),
                stopped: r.stopped,
            })
        })
        .transpose()?;
    Ok(artifact_shelf_sdk::output::GetShrinkStatusOutput {
        enabled: status.enabled,
        running: status.running,
        threshold_bytes: status.threshold,
        quality: i32::from(status.quality),
        age_days: i32::try_from(status.age_days).unwrap_or(i32::MAX),
        pending_count: status.pending.0,
        pending_bytes: status.pending.1,
        shrunk_count: status.totals.count,
        saved_bytes: status.totals.saved,
        last_shrunk_at: status.totals.last.as_deref().map(time).transpose()?,
        last_run,
    })
}

/// DB の字の時刻（RFC 3339）を、答えの時刻にする。読めなければ、その訳。
fn datetime(s: &str) -> Result<aws_smithy_types::DateTime, String> {
    time::OffsetDateTime::parse(s, &time::format_description::well_known::Rfc3339)
        .ok()
        .and_then(|t| aws_smithy_types::DateTime::from_nanos(t.unix_timestamp_nanos()).ok())
        .ok_or_else(|| format!("unreadable time in the DB: {s}"))
}
