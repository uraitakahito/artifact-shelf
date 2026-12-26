//! 手の道 `GET /api/backup`（DB の揃ったバックアップ）と `GET /api/logs`（残した記録）。0.8.x の server の同じ道と同じ振る舞い
//! （v0.8.0 の tag の tests/api.rs の backup の試験と tests/logs.rs を移した物）。
mod common;

use std::path::Path;
use std::time::Duration;

use artifact_shelf_server::runlog::RunLog;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use common::{App, PNG, error_type, get, html, refused, temp_db};
use http_body_util::BodyExt;
use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use tower::ServiceExt;

const SE: &str = "role=software-engineer&workspace=workspace:1";

/// DB の folder の中の、バックアップの一時の file の名（`pages.db.backup-…`）。
fn leftovers(db: &Path) -> Vec<String> {
    std::fs::read_dir(db.parent().unwrap())
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.contains(".backup-"))
        .collect()
}

/// 受けたバックアップを別の folder に置き、読むだけで開く（壊れていない・外のキーの崩れが無いことも見る）。
async fn open_copy(bytes: &[u8]) -> (SqlitePool, std::path::PathBuf) {
    let copy = temp_db("backup-copy");
    tokio::fs::write(&copy, bytes).await.unwrap();
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(SqliteConnectOptions::new().filename(&copy).read_only(true))
        .await
        .unwrap();
    let integrity: String = sqlx::query_scalar("pragma integrity_check")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(integrity, "ok");
    let broken: Vec<(String,)> = sqlx::query_as("select \"table\" from pragma_foreign_key_check")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert!(broken.is_empty(), "{broken:?}");
    (pool, copy)
}

#[tokio::test]
async fn backup_is_a_whole_sqlite_file_with_the_pages_and_the_files() {
    let app = App::start().await;
    app.place("p", "SKILLS-14", "plan", SE, &html("計画", "控えに入る字"))
        .await;
    app.place("p", "SKILLS-14", "plan", SE, "<p>2</p>").await;
    app.place_file(
        "p",
        "SKILLS-14",
        &format!("{SE}&name=a.png"),
        "image/png",
        PNG,
    )
    .await;
    app.place_file(
        "p",
        "SKILLS-14",
        &format!("{SE}&name=a.png"),
        "image/png",
        PNG,
    )
    .await;
    let (status, _, json) = app
        .remove_files("project=p&key=SKILLS-14&name=a.png&n=1")
        .await;
    assert_eq!(status, StatusCode::OK, "{json}");

    let (status, headers, bytes) = app.send(get("/api/backup")).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&bytes)
    );
    assert_eq!(
        headers.get(header::CONTENT_TYPE).unwrap(),
        "application/vnd.sqlite3"
    );
    assert_eq!(
        headers.get(header::CONTENT_DISPOSITION).unwrap(),
        "attachment; filename=\"pages.db\""
    );
    assert!(bytes.starts_with(b"SQLite format 3\0"));
    // 送り始めたら、一時の file は消す。
    assert_eq!(leftovers(&app.path), Vec::<String>::new());

    let (pool, copy) = open_copy(&bytes).await;
    let pages: Vec<(i64, Vec<u8>)> = sqlx::query_as("select n, body from pages order by n")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(pages.len(), 2);
    assert_eq!(pages[1], (2, b"<p>2</p>".to_vec()));
    let files: Vec<(i64, Vec<u8>)> = sqlx::query_as("select n, body from files")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(files, [(2, PNG.to_vec())]);
    let removed: i64 = sqlx::query_scalar("select count(*) from files_removed")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(removed, 1);
    pool.close().await;
    common::remove_db(&copy);
}

#[tokio::test]
async fn backup_of_an_empty_store_is_a_sqlite_file_too() {
    let app = App::start().await;
    let (status, _, bytes) = app.send(get("/api/backup")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(bytes.starts_with(b"SQLite format 3\0"));
    let (pool, copy) = open_copy(&bytes).await;
    pool.close().await;
    common::remove_db(&copy);
}

/// 時間切れは答えの頭までを数え、本文を送る間は数えない（大きな DB の file を送る途中で切らない）。
#[tokio::test]
async fn backup_body_is_not_cut_by_the_request_timeout() {
    let app = App::start_with(artifact_shelf_server::Config {
        backup_timeout: Duration::from_millis(500),
        ..Default::default()
    })
    .await;
    app.place("p", "k", "plan", SE, "<p>1</p>").await;
    let response = app.app.clone().oneshot(get("/api/backup")).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    // 時間切れの長さより後に読み始める。
    tokio::time::sleep(Duration::from_millis(800)).await;
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    assert!(bytes.starts_with(b"SQLite format 3\0"));
    let (pool, copy) = open_copy(&bytes).await;
    let pages: i64 = sqlx::query_scalar("select count(*) from pages")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(pages, 1);
    pool.close().await;
    common::remove_db(&copy);
}

/// `/api/backup` は、ほかの道の時間切れ（`timeout`）でなく、自分の長さ（`backup_timeout`）で切る（t-qka5。776 MB の DB を
/// 写すのに 5 秒を越えて 503 になった）。読む接続をみな握って 400 ms 後に放し、ほかの道の長さ（200 ms）より長く待たせる。
/// 同じ設定で、ほかの道の遅い答えは今までどおり 200 ms で 503 になる。
#[tokio::test]
async fn backup_is_cut_by_its_own_limit_not_the_request_timeout() {
    let app = App::start_with(artifact_shelf_server::Config {
        timeout: Duration::from_millis(200),
        ..Default::default()
    })
    .await;
    assert!(artifact_shelf_server::BACKUP_TIMEOUT > artifact_shelf_server::REQUEST_TIMEOUT);
    app.place("p", "k", "plan", SE, "<p>1</p>").await;
    let held = hold_reads(&app).await;
    let release = tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(400)).await;
        drop(held);
    });
    let started = std::time::Instant::now();
    let (status, _, bytes) = app.send(get("/api/backup")).await;
    let took = started.elapsed();
    release.await.unwrap();
    assert_eq!(
        status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&bytes)
    );
    assert!(took >= Duration::from_millis(400), "{took:?}");
    assert!(bytes.starts_with(b"SQLite format 3\0"));

    // ほかの道は今のまま: 書く接続を握ると、置く要求は 200 ms の時間切れで 503。
    let writer = app.db.write().acquire().await.unwrap();
    let (status, headers, json) = app.put("p", "k", "plan", SE, "<p>2</p>").await;
    drop(writer);
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{json}");
    assert_eq!(error_type(&headers), "Unavailable");
    assert!(
        json["message"].as_str().unwrap().contains("200 ms"),
        "{json}"
    );
}

/// バックアップを作る間に時間切れで待つのをやめても、一時の file は DB の隣に残らない（作る task が終わりまで走って名を消す）。
#[tokio::test]
async fn backup_cut_by_the_timeout_leaves_no_file_beside_the_db() {
    let app = App::start().await;
    // バックアップを作るのに 1 ms より長くかかる大きさにする。
    let big = format!("<p>{}</p>", "x".repeat(4 * 1024 * 1024));
    for _ in 0..4 {
        app.place("p", "k", "plan", SE, &big).await;
    }
    let short = artifact_shelf_server::app_with(
        app.db.clone(),
        artifact_shelf_server::Config {
            backup_timeout: Duration::from_millis(1),
            ..Default::default()
        },
    );
    let response = short.oneshot(get("/api/backup")).await.unwrap();
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    // 作る task が終わるのを待つ。task がまだ file を作り始めていない時に見ると空と見て通ってしまうので、
    // 読む接続がみな空く（task が接続を返した）まで待ってから見る。
    let mut held = Vec::new();
    for _ in 0..4 {
        held.push(app.db.read().acquire().await.unwrap());
    }
    drop(held);
    // 返した後の「開く・名を消す」が終わるまで。
    let started = std::time::Instant::now();
    while !leftovers(&app.path).is_empty() && started.elapsed() < Duration::from_secs(10) {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(leftovers(&app.path), Vec::<String>::new());
}

#[tokio::test]
async fn backup_from_outside_the_host_is_forbidden() {
    let app = App::start().await;
    let request = Request::get("/api/backup")
        .header(header::HOST, "evil.example")
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = app.send(request).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    refused(&headers, &body, "Forbidden");
}

/// 読む接続をみな握っておく（バックアップは読む接続で作るので、作ろうとすれば待って 503 になる）。
async fn hold_reads(app: &App) -> Vec<sqlx::pool::PoolConnection<sqlx::Sqlite>> {
    let mut held = Vec::new();
    for _ in 0..artifact_shelf_server::db::READS {
        held.push(app.db.read().acquire().await.unwrap());
    }
    held
}

fn backup_with(method: Method, name: &str, value: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri("/api/backup")
        .header(header::HOST, common::HOST)
        .header(name, value)
        .body(Body::empty())
        .unwrap()
}

/// browser の中のページからの要求（`<img src=…/api/backup>` など）は、バックアップを作る前に 403 で断る（t-qka5。同じ site・
/// 同じ口のページと、知らない値・`none` と並んだ値も t-w33t から）。
/// 読む接続をみな握っておき、断る答えが待たずに返ることで、作ろうとしていないことを見る（作ろうとする要求は 503 になる。対照）。
#[tokio::test]
async fn backup_for_a_page_in_the_browser_is_refused_before_it_is_made() {
    let app = App::start_with(artifact_shelf_server::Config {
        backup_timeout: Duration::from_millis(500),
        ..Default::default()
    })
    .await;
    let held = hold_reads(&app).await;
    for (name, value) in [
        ("origin", "http://evil.example"),
        ("origin", "http://127.0.0.1:8801"),
        ("origin", "null"),
        ("sec-fetch-site", "cross-site"),
        ("sec-fetch-site", "Cross-Site"),
        ("sec-fetch-site", "same-site"),
        ("sec-fetch-site", "same-origin"),
        ("sec-fetch-site", "Same-Origin"),
        ("sec-fetch-site", "something-new"),
        ("sec-fetch-site", ""),
        ("sec-fetch-site", "none, same-site"),
    ] {
        for method in [Method::GET, Method::HEAD] {
            let (status, headers, body) = app.send(backup_with(method.clone(), name, value)).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{method} {name}: {value}");
            assert_eq!(
                error_type(&headers),
                "Forbidden",
                "{method} {name}: {value}"
            );
            if method == Method::GET {
                let message = refused(&headers, &body, "Forbidden");
                assert_eq!(
                    message,
                    "browser の中のページからのバックアップの頼みは受けない"
                );
            } else {
                assert!(body.is_empty());
            }
        }
    }
    // `none` と `same-site` の 2 つの行で来ても断る。
    for method in [Method::GET, Method::HEAD] {
        let request = Request::builder()
            .method(method.clone())
            .uri("/api/backup")
            .header(header::HOST, common::HOST)
            .header("sec-fetch-site", "none")
            .header("sec-fetch-site", "same-site")
            .body(Body::empty())
            .unwrap();
        let (status, _, _) = app.send(request).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{method} none と same-site");
    }
    // 対照: 同じ握り方で、作ろうとする要求は待って 503 になる。
    let (status, _, _) = app.send(get("/api/backup")).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    drop(held);
}

/// `HEAD` は、バックアップを作らずに GET と同じ header を返す（本文は空）。
#[tokio::test]
async fn backup_head_answers_the_headers_without_making_one() {
    let app = App::start_with(artifact_shelf_server::Config {
        backup_timeout: Duration::from_millis(500),
        ..Default::default()
    })
    .await;
    let held = hold_reads(&app).await;
    let request = Request::head("/api/backup")
        .header(header::HOST, common::HOST)
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = app.send(request).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers.get(header::CONTENT_TYPE).unwrap(),
        "application/vnd.sqlite3"
    );
    assert_eq!(
        headers.get(header::CONTENT_DISPOSITION).unwrap(),
        "attachment; filename=\"pages.db\""
    );
    assert!(body.is_empty());
    drop(held);
}

/// 人が打った URL（`Sec-Fetch-Site: none`。大文字も）は、今どおりバックアップを返す（t-w33t の前は `same-origin`・`same-site`
/// も返していた）。`curl`・roster・CLI は `Origin` も `Sec-Fetch-Site` も付けない（上の試験の素の要求）。
#[tokio::test]
async fn backup_from_a_typed_url_is_served() {
    let app = App::start().await;
    for value in ["none", "None"] {
        let (status, _, bytes) = app
            .send(backup_with(Method::GET, "sec-fetch-site", value))
            .await;
        assert_eq!(status, StatusCode::OK, "{value}");
        assert!(bytes.starts_with(b"SQLite format 3\0"), "{value}");
    }
}

#[tokio::test]
async fn logs_are_the_marks_and_the_lines_as_text() {
    let dir = temp_db("logs").with_file_name("logs");
    let log = RunLog::at(dir.clone());
    log.start("9.9.9");
    let app = App::start_with(artifact_shelf_server::Config {
        runlog: Some(log),
        ..Default::default()
    })
    .await;
    let (status, headers, body) = app.send(get("/api/logs")).await;
    let body = String::from_utf8(body).unwrap();
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        headers.get(header::CONTENT_TYPE).unwrap(),
        "text/plain; charset=utf-8"
    );
    assert!(body.starts_with("== runs.log\n"), "{body}");
    assert!(body.contains(" start version=9.9.9\n"), "{body}");
    assert!(body.contains("== server.log (oldest first)\n"), "{body}");
    // host の外からの名では断る。
    let request = Request::get("/api/logs")
        .header(header::HOST, "evil.example")
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = app.send(request).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    refused(&headers, &body, "Forbidden");
    common::remove_db(&dir.with_file_name("pages.db"));
}

/// 記録の置き場を付けない道筋（Router を直に呼ぶ試験）では、`GET /api/logs` は 404 `NotFound`（0.8.x の server と同じく 404）。
#[tokio::test]
async fn logs_without_a_place_for_them_are_not_found() {
    let app = App::start().await;
    let (status, headers, body) = app.send(get("/api/logs")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(error_type(&headers), "NotFound");
    let message = refused(&headers, &body, "NotFound");
    assert!(message.contains("記録の置き場"), "{message}");
}
