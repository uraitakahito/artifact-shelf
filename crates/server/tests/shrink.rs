//! 古い画像を縮める（2.3.0。t-qka5 の plan-2。src/shrink.rs・src/squeeze.rs）。
//! 縮めの子は本物の binary（`artifact-shelf-server shrink`）。落ちる子・大きくする子は、子の代わりの小さな sh の script で見る。
mod common;

use std::io::Cursor;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use artifact_shelf_server::Config;
use artifact_shelf_server::shrink::Settings;
use axum::http::{StatusCode, header};
use common::{App, PNG, scalar};
use image::{ImageFormat, Rgb, RgbImage};
use serde_json::Value;
use sha2::{Digest, Sha256};

const SE: &str = "role=software-engineer&workspace=workspace:1";
/// 置いて日のたった時刻（取り込みの createdAt）。
const OLD: &str = "createdAt=2026-01-01T00%3A00%3A00Z";

/// 縮める設定（試験の長さ: 線は 0 byte・1 日・回の間 50 ms・合計はいつでも引く）。子は `program`。
fn settings(program: PathBuf) -> Settings {
    Settings {
        threshold: 0,
        age: Duration::from_secs(24 * 60 * 60),
        gap: Duration::from_millis(50),
        check_every: Duration::ZERO,
        item_limit: Duration::from_secs(20),
        ..Settings::new(program)
    }
}

/// 本物の縮めの子。
fn real() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_artifact-shelf-server"))
}

/// 縮めの子の代わりの sh の script（`body` を中身にした、動かせる file）。
fn fake(tag: &str, body: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "artifact-shelf-fake-child-{tag}-{}.sh",
        std::process::id()
    ));
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

async fn app(settings: Settings) -> App {
    App::start_with(Config {
        shrink: settings,
        ..Config::default()
    })
    .await
}

/// なだらかな色の写真のような png（png では大きく、非可逆の WebP では小さくなる）。
fn photo(seed: u8) -> Vec<u8> {
    let img = RgbImage::from_fn(96, 96, |x, y| {
        Rgb([
            (x * 2) as u8 ^ seed,
            (y * 2) as u8,
            ((x + y) as u8).wrapping_mul(3),
        ])
    });
    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, ImageFormat::Png).unwrap();
    out.into_inner()
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// file を置き、201 を見て、答えの JSON を返す。
async fn place(app: &App, name: &str, query: &str, content_type: &str, body: &[u8]) -> Value {
    let (status, _, json) = app
        .put_file(
            "p",
            "K-1",
            &format!("{SE}&name={name}&{query}"),
            Some(content_type),
            body.to_vec(),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{json}");
    json
}

/// 縮めの今の様子（`GET /api/shrink`）。
async fn status(app: &App) -> Value {
    let (code, _, json) = app.json("/api/shrink").await;
    assert_eq!(code, StatusCode::OK, "{json}");
    json
}

/// 候補が 0 になり、回が止まるまで待つ（10 秒まで）。
async fn settle(app: &App) -> Value {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let json = status(app).await;
        if json["pendingCount"] == 0 && json["running"] == false && !json["lastRun"].is_null() {
            return json;
        }
        assert!(Instant::now() < deadline, "縮めが終わらない: {json}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// 一覧の file（名で引く）。
async fn listed(app: &App, name: &str) -> Value {
    let (_, _, json) = app.json(&format!("/api/files?key=K-1&q={name}")).await;
    json["files"][0].clone()
}

#[tokio::test]
async fn old_images_over_the_line_become_webp_and_keep_their_original_values() {
    let app = app(settings(real())).await;
    let old = photo(0);
    place(&app, "old.png", OLD, "image/png", &old).await;
    let fresh = photo(1);
    place(&app, "fresh.png", "", "image/png", &fresh).await;
    place(&app, "note.txt", OLD, "text/plain", b"text").await;
    let done = settle(&app).await;

    let file = listed(&app, "old").await;
    assert_eq!(file["type"], "image/webp", "{file}");
    assert_eq!(file["ext"], "png");
    assert_eq!(file["path"], "/p/K-1/files/old-1.png");
    assert!(file["shrunkAt"].as_str().is_some(), "{file}");
    assert_eq!(file["originalSize"], old.len());
    assert_eq!(file["originalSha256"], sha256(&old));
    assert_eq!(file["originalType"], "image/png");
    let size = file["size"].as_u64().unwrap() as usize;
    assert!(size < old.len(), "{size} < {}", old.len());

    let (code, headers, body) = app.get("/p/K-1/files/old-1.png").await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(headers[header::CONTENT_TYPE], "image/webp");
    // 縮めた物は、書き戻し（unshrink）で元の png に戻りうるので、1 日だけ cache させる。
    assert_eq!(headers[header::CACHE_CONTROL], "max-age=86400");
    assert_eq!(body.len(), size);
    assert_eq!(file["sha256"], sha256(&body));
    let img = image::load_from_memory_with_format(&body, ImageFormat::WebP).unwrap();
    assert_eq!((img.width(), img.height()), (96, 96));

    // 新しい png と、画像でない file は触らない。新しい png は後で縮めうるので、1 日だけ cache させる。
    let file = listed(&app, "fresh").await;
    assert_eq!(file["type"], "image/png");
    assert!(file["shrunkAt"].is_null(), "{file}");
    let (_, headers, body) = app.get("/p/K-1/files/fresh-1.png").await;
    assert_eq!(body, fresh);
    assert_eq!(headers[header::CACHE_CONTROL], "max-age=86400");
    let (_, headers, body) = app.get("/p/K-1/files/note-1.txt").await;
    assert_eq!(body, b"text");
    assert_eq!(
        headers[header::CACHE_CONTROL],
        "max-age=31536000, immutable"
    );

    assert_eq!(done["enabled"], true);
    assert_eq!(done["shrunkCount"], 1);
    assert_eq!(done["savedBytes"], old.len() - size);
    assert!(done["lastShrunkAt"].as_str().is_some(), "{done}");
    assert_eq!(done["lastRun"]["shrunk"], 1);
    assert_eq!(done["lastRun"]["savedBytes"], old.len() - size);
    assert!(done["lastRun"]["stopped"].is_null(), "{done}");
    assert_eq!(done["thresholdBytes"], 0);
    assert_eq!(done["quality"], 60);
    assert_eq!(done["ageDays"], 1);
}

#[tokio::test]
async fn below_the_line_nothing_is_shrunk() {
    let app = app(Settings {
        threshold: 1024 * 1024,
        ..settings(real())
    })
    .await;
    let old = photo(0);
    place(&app, "old.png", OLD, "image/png", &old).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    let json = status(&app).await;
    assert_eq!(json["pendingCount"], 1, "{json}");
    assert_eq!(json["pendingBytes"], old.len());
    assert_eq!(json["shrunkCount"], 0);
    assert!(json["lastRun"].is_null(), "{json}");
    assert_eq!(app.get("/p/K-1/files/old-1.png").await.2, old);
}

#[tokio::test]
async fn shrinking_off_leaves_everything_and_still_counts() {
    let app = app(Settings {
        enabled: false,
        ..settings(real())
    })
    .await;
    place(&app, "old.png", OLD, "image/png", &photo(0)).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    let json = status(&app).await;
    assert_eq!(json["enabled"], false);
    assert_eq!(json["pendingCount"], 1, "{json}");
    assert!(json["lastRun"].is_null(), "{json}");
}

/// 回は `batch` 件まで。長さの上限を越えたら、その件を終えて止め、間を空けて次の回で続け、候補が 0 になるまで続ける。
#[tokio::test]
async fn runs_keep_going_in_batches_until_nothing_is_left() {
    let app = app(Settings {
        batch: 2,
        run_limit: Duration::ZERO,
        ..settings(real())
    })
    .await;
    for i in 0..5u8 {
        place(&app, &format!("old{i}.png"), OLD, "image/png", &photo(i)).await;
    }
    let done = settle(&app).await;
    assert_eq!(done["shrunkCount"], 5, "{done}");
    // 上限が 0 なので、どの回も 1 件を終えて止める（最後の回は、残りが無いので見終える）。
    assert_eq!(done["lastRun"]["shrunk"], 1, "{done}");
    assert!(done["lastRun"]["stopped"].is_null(), "{done}");
}

#[tokio::test]
async fn too_many_pixels_and_bigger_results_are_skipped_and_kept() {
    let app = app(Settings {
        max_pixels: 100,
        ..settings(real())
    })
    .await;
    let old = photo(0);
    place(&app, "big.png", OLD, "image/png", &old).await;
    let done = settle(&app).await;
    assert_eq!(done["lastRun"]["skipped"], 1, "{done}");
    assert_eq!(done["shrunkCount"], 0);
    assert_eq!(app.get("/p/K-1/files/big-1.png").await.2, old);
    let skip: String = scalar(&app, "select skip from file_shrinks").await;
    assert_eq!(skip, "large");
    // 飛ばした物は替わらないので、cache を長くする。
    let (_, headers, _) = app.get("/p/K-1/files/big-1.png").await;
    assert_eq!(
        headers[header::CACHE_CONTROL],
        "max-age=31536000, immutable"
    );

    // 子が元より大きい物を返したら、替えずに飛ばす。
    let child = fake("bigger", "cat; echo more");
    let app = app_with_child(&child).await;
    place(&app, "small.png", OLD, "image/png", PNG).await;
    settle(&app).await;
    assert_eq!(app.get("/p/K-1/files/small-1.png").await.2, PNG);
    let skip: String = scalar(&app, "select skip from file_shrinks").await;
    assert_eq!(skip, "bigger");
    let _ = std::fs::remove_file(child);
}

async fn app_with_child(child: &std::path::Path) -> App {
    app(settings(child.to_owned())).await
}

/// 子が落ちても（memory が尽きて止められた・時間を過ぎた）、server は答え続け、1 度目は次の回で試し直し、2 度目で飛ばす。
#[tokio::test]
async fn a_failing_child_is_retried_once_and_then_skipped() {
    for (tag, body, limit) in [
        ("killed", "kill -9 $$", Duration::from_secs(20)),
        ("slow", "sleep 5", Duration::from_millis(200)),
    ] {
        let child = fake(tag, body);
        let app = app(Settings {
            item_limit: limit,
            ..settings(child.clone())
        })
        .await;
        place(&app, "old.png", OLD, "image/png", PNG).await;
        let done = settle(&app).await;
        assert_eq!(done["lastRun"]["failed"], 1, "{tag}: {done}");
        assert_eq!(done["shrunkCount"], 0);
        let skip: String = scalar(&app, "select skip from file_shrinks").await;
        assert_eq!(skip, "failed", "{tag}");
        assert_eq!(app.get("/p/K-1/files/old-1.png").await.2, PNG);
        let (code, _, _) = app.get("/healthz").await;
        assert_eq!(code, StatusCode::OK);
        let _ = std::fs::remove_file(child);
    }
}

/// 子を起こせない（環境のせい。file のせいでない）時は、回を止め、file に印を付けない（2 度続いても failed にしない）。
#[tokio::test]
async fn a_child_that_cannot_start_stops_the_run_and_marks_nothing() {
    let app = app(settings(PathBuf::from(
        "/nonexistent/artifact-shelf-server",
    )))
    .await;
    place(&app, "old.png", OLD, "image/png", PNG).await;
    let deadline = Instant::now() + Duration::from_secs(10);
    let done = loop {
        let json = status(&app).await;
        if json["running"] == false && !json["lastRun"].is_null() {
            break json;
        }
        assert!(Instant::now() < deadline, "回が終わらない: {json}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    let stopped = done["lastRun"]["stopped"].as_str().unwrap_or_default();
    assert!(stopped.starts_with("spawn: "), "{done}");
    assert_eq!(done["lastRun"]["failed"], 0);
    // もう 1 度きっかけを与えても、印は付かない。
    place(&app, "other.png", OLD, "image/png", PNG).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(app.count("file_shrinks").await, 0);
    assert_eq!(status(&app).await["pendingCount"], 2);
}

/// 読んだ後に置き直された・消された物は替えない（元の SHA-256 が合う時だけ替える）。
#[tokio::test]
async fn only_the_bytes_that_were_read_are_swapped() {
    let app = App::start().await;
    place(&app, "old.png", OLD, "image/png", PNG).await;
    let id: i64 = scalar(&app, "select id from files").await;
    assert!(
        !app.db
            .swap_shrunk(id, &"0".repeat(64), b"webp", "aa")
            .await
            .unwrap()
    );
    assert!(
        !app.db
            .skip_shrink(id, &"0".repeat(64), "large")
            .await
            .unwrap()
    );
    assert_eq!(app.count("file_shrinks").await, 0);
    assert!(
        app.db
            .swap_shrunk(id, &sha256(PNG), b"webp", "aa")
            .await
            .unwrap()
    );
    // 2 度は替えない。
    assert!(!app.db.swap_shrunk(id, "aa", b"webp2", "bb").await.unwrap());
    // file を消すと、縮めの記録も消える。
    let (code, _, _) = app.remove_files("project=p").await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(app.count("file_shrinks").await, 0);
    assert_eq!(app.foreign_key_violations().await, 0);
}

/// 取り込み: 置き場が縮めた file を、縮めた物のまま置ける（`shrunk=true`）。縮めた印が付き、二度と縮めない。
#[tokio::test]
async fn a_shrunk_file_can_be_imported_as_shrunk() {
    let app = app(settings(real())).await;
    let Ok(artifact_shelf_server::squeeze::Outcome::Webp(webp)) =
        artifact_shelf_server::squeeze::squeeze(&photo(0), 60.0, u64::MAX)
    else {
        panic!("縮めなかった");
    };
    let original = sha256(&photo(0));
    let json = place(
        &app,
        "shot.png",
        &format!("{OLD}&n=3&shrunk=true&originalSize=1234&originalSha256={original}&originalType=image%2Fpng"),
        "image/webp",
        &webp,
    )
    .await;
    assert_eq!(json["path"], "/p/K-1/files/shot-3.png");
    assert_eq!(json["type"], "image/webp");
    assert_eq!(json["size"], webp.len());
    assert!(json["shrunkAt"].as_str().is_some(), "{json}");
    assert_eq!(json["originalSize"], 1234);
    assert_eq!(json["originalSha256"], original);
    assert_eq!(json["originalType"], "image/png");
    // 元の値が分からなければ、書かずに置ける。
    let json = place(&app, "other.jpg", "shrunk=true", "image/webp", &webp).await;
    assert!(json["shrunkAt"].as_str().is_some(), "{json}");
    assert!(json["originalSize"].is_null(), "{json}");
    let (_, headers, body) = app.get("/p/K-1/files/shot-3.png").await;
    assert_eq!(headers[header::CONTENT_TYPE], "image/webp");
    assert_eq!(body, webp);
    let json = status(&app).await;
    assert_eq!(json["pendingCount"], 0, "{json}");
    assert_eq!(json["shrunkCount"], 2);

    for (name, query, content_type, body, want) in [
        (
            "a.webp",
            "shrunk=true",
            "image/webp",
            &webp[..],
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
        ),
        (
            "a.png",
            "shrunk=true",
            "image/png",
            &webp[..],
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
        ),
        (
            "a.png",
            "shrunk=true",
            "image/webp",
            PNG,
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
        ),
        (
            "a.png",
            "originalSize=10",
            "image/png",
            PNG,
            StatusCode::BAD_REQUEST,
        ),
        // 縮めた物と名乗らない WebP は、今までどおり拡張子の種類で見る。
        (
            "a.png",
            "",
            "image/webp",
            &webp[..],
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
        ),
        (
            "a.png",
            "shrunk=true&originalType=image%2Fgif",
            "image/webp",
            &webp[..],
            StatusCode::BAD_REQUEST,
        ),
    ] {
        let (code, _, json) = app
            .put_file(
                "p",
                "K-1",
                &format!("{SE}&name={name}&{query}"),
                Some(content_type),
                body.to_vec(),
            )
            .await;
        assert_eq!(code, want, "{name} {query} {content_type}: {json}");
    }
}

/// 書き戻し: 縮める前のバックアップから、縮めた file の元の中身と値を戻し、二度と縮めない。
#[tokio::test]
async fn unshrink_writes_the_originals_back_from_a_backup() {
    let app = app(settings(real())).await;
    let old = photo(0);
    place(&app, "old.png", OLD, "image/png", &old).await;
    settle(&app).await;
    assert_eq!(listed(&app, "old").await["type"], "image/webp");

    // 縮める前のバックアップの代わりに、縮めを元に戻した写しを作る（同じ id の行に元の中身）。
    let backup =
        std::env::temp_dir().join(format!("artifact-shelf-unshrink-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&backup);
    app.execute(&format!("vacuum into '{}'", backup.display()))
        .await;
    {
        let pool = sqlx::SqlitePool::connect(&format!("sqlite://{}", backup.display()))
            .await
            .unwrap();
        sqlx::query("update files set body = ?1, size = ?2, sha256 = ?3, type = 'image/png'")
            .bind(&old)
            .bind(old.len() as i64)
            .bind(sha256(&old))
            .execute(&pool)
            .await
            .unwrap();
        pool.close().await;
    }
    let (restored, missing) = app.db.unshrink_from(&backup).await.unwrap();
    assert_eq!((restored, missing), (1, 0));
    let file = listed(&app, "old").await;
    assert_eq!(file["type"], "image/png");
    assert!(file["shrunkAt"].is_null(), "{file}");
    assert_eq!(app.get("/p/K-1/files/old-1.png").await.2, old);
    let skip: String = scalar(&app, "select skip from file_shrinks").await;
    assert_eq!(skip, "restored");
    // 書き戻した物は二度と縮めないので、cache を長くする。
    let (_, headers, _) = app.get("/p/K-1/files/old-1.png").await;
    assert_eq!(
        headers[header::CACHE_CONTROL],
        "max-age=31536000, immutable"
    );
    // 2 度目は戻す物が無い。
    assert_eq!(app.db.unshrink_from(&backup).await.unwrap(), (0, 0));

    // 命令は、戻す先の DB が無ければ（volume の名か ARTIFACT_SHELF_DB の誤り）、空の DB を作らずに 1 で終わる。
    let missing_db =
        std::env::temp_dir().join(format!("artifact-shelf-no-db-{}.db", std::process::id()));
    let out = std::process::Command::new(real())
        .arg("unshrink")
        .arg(&backup)
        .env("ARTIFACT_SHELF_DB", &missing_db)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("no such db"));
    assert!(!missing_db.exists());
    let _ = std::fs::remove_file(backup);
}
