//! 手の道（Smithy の定義の外）のうち、DB のバックアップと記録の物。0.8.x の server の `GET /api/backup`・`GET /api/logs` と同じ振る舞い
//! （castlist の server の crates/server/src/hand.rs と同じ作り）。
//! - `GET /api/backup`: 動かしたまま、DB の揃ったバックアップを 1 つの SQLite の file で返す
//!   （`(umask 077 && curl -fsS -o ~/artifact-shelf-backups/artifact-shelf-<日時>.db http://127.0.0.1:8801/api/backup)`。
//!   置き場と mode は docs の run.md の「DB のバックアップを取る」）。browser の中のページからの要求は断り、`HEAD` では作らない
//!   （local-issues の server の crates/server/src/hand.rs と同じ守り）。
//! - `GET /api/logs`: 残した記録（終わり方の印と、時刻つきの行）を、古い順の字で返す。記録の置き場が無ければ 404 `NotFound`
//!   （0.8.x の server と同じく 404）。
//!
//! 誤りは、生成した層と同じ restJson1 の形（`Unavailable`・`InternalError`・`NotFound`。[`crate::errors::reply`]）。
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use tokio_util::io::ReaderStream;

use crate::db::{BackupError, Db};
use crate::errors::{Failure, reply};
use crate::guard::Head;
use crate::i18n::text;
use crate::runlog::RunLog;

/// backup と logs の道。
pub fn routes(db: Arc<Db>, runlog: Option<RunLog>) -> Router {
    Router::new()
        .route("/api/backup", get(backup))
        .with_state(db)
        .route("/api/logs", get(move || logs(runlog.clone())))
}

/// バックアップの答えの header。
const BACKUP_HEADERS: [(header::HeaderName, &str); 2] = [
    (header::CONTENT_TYPE, "application/vnd.sqlite3"),
    (
        header::CONTENT_DISPOSITION,
        "attachment; filename=\"pages.db\"",
    ),
];

/// バックアップを作って開いた file を送る（作り方は [`Db::backup`]）。守りの層の時間切れは送り始めるまで（バックアップを作る間）を
/// 数えるので、作るのに 120 秒（[`crate::BACKUP_TIMEOUT`]。ほかの道の 5 秒とは別）を過ぎれば 503 になる（一時の file は残らない）。送る間は数えないので、大きな DB でも切らない。
/// - GET でも DB をまるごと写す重い仕事なので、browser の中のページからの要求（`Origin` か `Sec-Fetch-Site: cross-site`）は、
///   作る前に 403 `Forbidden` で断る（ほかの site のページに `<img src=…/api/backup>` を繰り返し読ませて、CPU と volume の
///   書き込みを使わせない。中身はそのページから読めない）。守りの層は `GET`・`HEAD` の `Origin` を通すので、ここで見る。
/// - `HEAD` には、バックアップを作らずに header だけを返す。
async fn backup(
    State(db): State<Arc<Db>>,
    head: Option<axum::Extension<Head>>,
    headers: HeaderMap,
) -> Response {
    let cross_site = headers
        .get("sec-fetch-site")
        .is_some_and(|v| v.as_bytes().eq_ignore_ascii_case(b"cross-site"));
    if headers.contains_key(header::ORIGIN) || cross_site {
        return reply(
            StatusCode::FORBIDDEN,
            "Forbidden",
            &text("backup-from-page"),
        );
    }
    if head.is_some() {
        return BACKUP_HEADERS.into_response();
    }
    let file = match db.backup().await {
        Ok(file) => Ok(tokio::fs::File::from_std(file)),
        Err(BackupError::Db(e)) => return Failure::db("backup", e).reply(),
        Err(BackupError::Io(e)) => Err(e),
    };
    match file {
        Ok(file) => (BACKUP_HEADERS, Body::from_stream(ReaderStream::new(file))).into_response(),
        Err(e) => Failure::data("backup", &e).reply(),
    }
}

/// 印と記録を読む（塞ぐ読み方なので、tokio の糸の外で）。多くて 4 MiB と 64 KiB。
async fn logs(runlog: Option<RunLog>) -> Response {
    let Some(runlog) = runlog else {
        return reply(StatusCode::NOT_FOUND, "NotFound", &text("logs-missing"));
    };
    match tokio::task::spawn_blocking(move || runlog.read_all()).await {
        Ok(text) => ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], text).into_response(),
        Err(e) => Failure::data("logs", &e).reply(),
    }
}
