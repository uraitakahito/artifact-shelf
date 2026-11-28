//! 外に出す文の言語（AI-48）。pagetray は、頼みの `Accept-Language` を見て、誤りの文を日本語か英語で返す。
//! - 並びを前から見て、初めに当たった `ja`・`en`。header が無い・`*`・どちらでもない言語は、英語。
//! - 守りの層（Host・Origin・本文の上限・時間切れ）と手の道が断る文も、同じ決まりで返す。
//! - 誤りの種類（`X-Amzn-Errortype`）と状態の数は、言語で変わらない。
//!
//! ほかの試験は、共通の送り方（tests/common の `App::send`）が日本語を頼む。ここは `App::send_raw` で、何も足さずに送る。
mod common;

use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use common::{App, HOST, error_type, get, put_page};
use serde_json::Value;

/// 要求に言語を付ける。
fn in_language(mut request: Request<Body>, language: &'static str) -> Request<Body> {
    request
        .headers_mut()
        .insert(header::ACCEPT_LANGUAGE, language.parse().unwrap());
    request
}

/// 何も足さずに送り、状態・誤りの種類・`message` を返す。
async fn refused(app: &App, request: Request<Body>) -> (StatusCode, String, String) {
    let (status, headers, bytes) = app.send_raw(request).await;
    let body = String::from_utf8_lossy(&bytes).into_owned();
    let json: Value = serde_json::from_str(&body).unwrap_or_else(|e| panic!("{e}: {body}"));
    let message = json["message"].as_str().unwrap_or_else(|| panic!("{body}"));
    (status, error_type(&headers).to_owned(), message.to_owned())
}

/// 断られる要求（Host が違う）。
fn foreign_host() -> Request<Body> {
    Request::get("/healthz")
        .header(header::HOST, "evil.example")
        .body(Body::empty())
        .unwrap()
}

const HOST_JA: &str = "Host は 127.0.0.1 か localhost だけを受ける";
const HOST_EN: &str = "Only Host 127.0.0.1 or localhost is accepted";

#[tokio::test]
async fn 言語を付けない頼みには_英語で返す() {
    let app = App::start().await;
    let (status, kind, message) = refused(&app, foreign_host()).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(kind, "Forbidden");
    assert_eq!(message, HOST_EN);
}

#[tokio::test]
async fn 頼みの言語の並びを前から見て_初めに当たった言語で返す() {
    let app = App::start().await;
    for (language, want) in [
        ("ja", HOST_JA),
        ("ja-JP", HOST_JA),
        ("ja,en;q=0.9", HOST_JA),
        ("en", HOST_EN),
        ("en-US,ja;q=0.8", HOST_EN),
        ("fr-CH, fr;q=0.9, ja;q=0.8", HOST_JA),
        ("fr", HOST_EN),
        ("*", HOST_EN),
    ] {
        let (status, kind, message) = refused(&app, in_language(foreign_host(), language)).await;
        // 状態と種類は、言語で変わらない。
        assert_eq!(status, StatusCode::FORBIDDEN, "{language}");
        assert_eq!(kind, "Forbidden", "{language}");
        assert_eq!(message, want, "{language}");
    }
}

const PAGES: &str = "/api/projects/p/keys/k/kinds/plan/pages?role=tpm";

fn write_with_origin() -> Request<Body> {
    let mut request = put_page(PAGES, "<p>x</p>");
    request
        .headers_mut()
        .insert(header::ORIGIN, format!("http://{HOST}").parse().unwrap());
    request
}

#[tokio::test]
async fn origin_の付いた書く要求を断る文も_頼みの言語で返す() {
    let app = App::start().await;
    let (_, kind, message) = refused(&app, write_with_origin()).await;
    assert_eq!(kind, "Forbidden");
    assert_eq!(message, "Pages in the browser cannot write");
    let (_, _, message) = refused(&app, in_language(write_with_origin(), "ja")).await;
    assert_eq!(message, "browser の中のページからは書けない");
}

/// 上限を超えると言う要求（`Content-Length` だけが大きい。読まずに断られる）。
fn too_large() -> Request<Body> {
    let mut request = put_page(PAGES, "<p>x</p>");
    request.headers_mut().insert(
        header::CONTENT_LENGTH,
        (pagetray_server::MAX_BODY + 1).to_string().parse().unwrap(),
    );
    request
}

#[tokio::test]
async fn 本文の上限を超えた時の文も_頼みの言語で返す() {
    let app = App::start().await;
    let (status, kind, message) = refused(&app, too_large()).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(kind, "PayloadTooLarge");
    assert_eq!(message, "The body is too large (up to 16 MiB)");
    let (_, _, message) = refused(&app, in_language(too_large(), "ja")).await;
    assert_eq!(message, "本文が大きすぎる（16 MiB まで）");
}

#[tokio::test]
async fn 時間切れの文も_頼みの言語で返す() {
    // 時間切れを短くし、1 本だけの書く接続を握って置く操作を待たせる（tests/guard.rs の時間切れの試験と同じ）。
    let app = App::start_with(pagetray_server::Config {
        timeout: Duration::from_millis(200),
        ..Default::default()
    })
    .await;
    let held = app.db.write().acquire().await.expect("書く接続");
    let (status, kind, message) = refused(&app, put_page(PAGES, "<p>x</p>")).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(kind, "Unavailable");
    assert_eq!(
        message,
        "Took too long (200 ms). Wait a moment and send again"
    );
    let (_, _, message) = refused(&app, in_language(put_page(PAGES, "<p>x</p>"), "ja")).await;
    assert_eq!(
        message,
        "時間がかかりすぎた（200 ms）。少し待ってから送り直す"
    );
    drop(held);
}

#[tokio::test]
async fn 混んでいる時の文も_頼みの言語で返す() {
    // 書く接続を握ったまま、時間切れ（既定）より先に、書く接続の待ちが切れる。生成した handler の返す誤りの道。
    let app = App::start().await;
    let held = app.db.write().acquire().await.expect("書く接続");
    let (status, kind, message) =
        refused(&app, in_language(put_page(PAGES, "<p>x</p>"), "en")).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(kind, "Unavailable");
    assert_eq!(message, "Busy. Wait a moment and send again");
    let (_, _, message) = refused(&app, in_language(put_page(PAGES, "<p>x</p>"), "ja")).await;
    assert_eq!(message, "混んでいる。少し待ってから送り直す");
    drop(held);
}

#[tokio::test]
async fn 手の道が断る文も_頼みの言語で返す() {
    // 記録の置き場を付けない道筋（Router を直に呼ぶ試験）では、`GET /api/logs` は 404。
    let app = App::start().await;
    let (status, kind, message) = refused(&app, get("/api/logs")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(kind, "NotFound");
    assert_eq!(message, "There is no log directory");
    let (_, _, message) = refused(&app, in_language(get("/api/logs"), "ja")).await;
    assert_eq!(message, "記録の置き場が無い");
}

#[tokio::test]
async fn 共通の送り方は_日本語を頼む() {
    // ほかの試験が使う送り方（App::send）は、言語を付けていない要求に日本語を頼む（roster と同じ）。
    let app = App::start().await;
    let (_, _, body) = app.send(foreign_host()).await;
    assert!(String::from_utf8_lossy(&body).contains(HOST_JA));
    // 付けてあれば、そのまま。
    let (_, _, body) = app.send(in_language(foreign_host(), "en")).await;
    assert!(String::from_utf8_lossy(&body).contains(HOST_EN));
}
