//! 送り手の新しい名（`sessionIssuer`・`sessionRef`・絞りの `session`）と、古い名（`actorIssuer`・`actorRef`・
//! `actor`）。1.1.0 は両方を受け、古い名で来た要求を数えて（`/healthz` の `legacySenderQueries`）server.log に
//! `legacy-sender-query` の行を書く。答えの `sender` には `session` と古い名 `actor` の両方を載せる。古い名は 2.0.0 で断る。
mod common;

use std::time::Duration;

use axum::http::StatusCode;
use common::castlist::{ACTOR_A, ACTOR_B, Fake, NAME_A};
use common::server::Server;
use common::{App, PNG, error_type, get, remove_db, temp_db};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

const SE: &str = "role=software-engineer&workspace=workspace:1";
const NEW_A: &str = "sessionIssuer=tpm&sessionRef=claude.session%3Aa";
const OLD_A: &str = "actorIssuer=tpm&actorRef=claude.session%3Aa";
const OLD_PM: &str = "actorIssuer=tpm&actorRef=tpm.person%3Apm";

fn query(sender: &str) -> String {
    format!("{SE}&{sender}")
}

async fn legacy_count(app: &App) -> i64 {
    let (status, _, json) = app.json("/healthz").await;
    assert_eq!(status, StatusCode::OK, "{json}");
    json["legacySenderQueries"]
        .as_i64()
        .unwrap_or_else(|| panic!("{json}"))
}

/// 新しい名だけ・古い名だけ・両方（同じ値）で置けて、どれも同じ送り手になる。古い名を使った要求だけを数える。
#[tokio::test]
async fn new_old_and_both_names_place_the_same_sender() {
    let fake = Fake::start().await;
    let app = App::with_castlist(&fake.url).await;
    for (sender, counted) in [(NEW_A, 0), (OLD_A, 1), (&*format!("{NEW_A}&{OLD_A}"), 2)] {
        let (status, _, json) = app.put("p", "k", "plan", &query(sender), "<p>x</p>").await;
        assert_eq!(status, StatusCode::CREATED, "{sender}: {json}");
        assert_eq!(json["sender"]["ref"], "claude.session:a", "{json}");
        assert_eq!(json["sender"]["session"]["id"], ACTOR_A, "{json}");
        assert_eq!(json["sender"]["actor"], json["sender"]["session"], "{json}");
        assert_eq!(legacy_count(&app).await, counted, "{sender}");
    }
    let senders = app.senders().await;
    assert_eq!(senders.len(), 3);
    assert!(senders.iter().all(|s| s == &senders[0]), "{senders:?}");
    // file も同じ。
    let (status, _, json) = app
        .put_file(
            "p",
            "k",
            &format!("{}&name=a.png", query(OLD_A)),
            Some("image/png"),
            PNG,
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{json}");
    assert_eq!(json["sender"]["session"]["name"], NAME_A, "{json}");
    assert_eq!(json["sender"]["actor"]["name"], NAME_A, "{json}");
    assert_eq!(legacy_count(&app).await, 3);
}

/// 新旧で値が違う・片方の組が欠けた要求は 400 で、何も置かない（castlist にも聞かない）。
#[tokio::test]
async fn mismatched_or_half_pairs_are_refused() {
    let fake = Fake::start().await;
    let app = App::with_castlist(&fake.url).await;
    for (sender, message) in [
        (
            format!("{NEW_A}&{OLD_PM}"),
            "sessionIssuer・sessionRef と、古い名 actorIssuer・actorRef の値が違う",
        ),
        (
            "sessionIssuer=tpm".to_owned(),
            "sessionIssuer と sessionRef（送り手）は、両方書くか、両方書かない",
        ),
        (
            "actorRef=claude.session%3Aa".to_owned(),
            "sessionIssuer と sessionRef（送り手）は、両方書くか、両方書かない",
        ),
    ] {
        let (status, headers, json) = app.put("p", "k", "plan", &query(&sender), "<p>x</p>").await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{sender}: {json}");
        assert_eq!(error_type(&headers), "ValidationException", "{json}");
        assert!(
            json["message"].as_str().unwrap_or("").starts_with(message),
            "{sender}: {json}"
        );
        let (status, _, json) = app
            .put_file(
                "p",
                "k",
                &format!("{}&name=a.png", query(&sender)),
                Some("image/png"),
                PNG,
            )
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{sender}: {json}");
    }
    assert!(fake.requests().is_empty());
    assert_eq!(app.count("pages").await, 0);
    assert_eq!(app.count("files").await, 0);
    assert_eq!(app.count("senders").await, 0);
}

/// castlist に無い送り手の 400 は、`fieldList` の path が要求の使った名になる。
#[tokio::test]
async fn an_unknown_sender_points_at_the_name_used() {
    let fake = Fake::start().await;
    let app = App::with_castlist(&fake.url).await;
    for (sender, path) in [
        (
            "sessionIssuer=tpm&sessionRef=claude.session%3Anobody",
            "/sessionRef",
        ),
        (
            "actorIssuer=tpm&actorRef=claude.session%3Anobody",
            "/actorRef",
        ),
    ] {
        let (status, _, json) = app.put("p", "k", "plan", &query(sender), "<p>x</p>").await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{json}");
        assert_eq!(json["fieldList"][0]["path"], path, "{json}");
    }
}

/// 一覧の絞りは、新しい名 `session` と古い名 `actor` のどちらでも同じ物を返す。古い名だけを数える。
/// 両方を書いて値が違えば 400。一覧の行の `sender` にも、`session` と `actor` の両方が載る。
#[tokio::test]
async fn the_list_filter_takes_both_names() {
    let fake = Fake::start().await;
    let app = App::with_castlist(&fake.url).await;
    app.place("p", "k", "plan", &query(NEW_A), "<p>x</p>").await;
    app.place("p", "k", "brief", &query(OLD_PM), "<p>x</p>")
        .await;
    app.place_file(
        "p",
        "k",
        &format!("{}&name=a.png", query(NEW_A)),
        "image/png",
        PNG,
    )
    .await;
    let before = legacy_count(&app).await;
    let page = ["/p/k/plan-1.html"];
    let file = ["/p/k/files/a-1.png"];
    assert_eq!(app.paths(&format!("session={ACTOR_A}")).await, page);
    assert_eq!(app.file_paths(&format!("session={ACTOR_A}")).await, file);
    assert_eq!(legacy_count(&app).await, before);
    assert_eq!(app.paths(&format!("actor={ACTOR_A}")).await, page);
    assert_eq!(app.file_paths(&format!("actor={ACTOR_A}")).await, file);
    assert_eq!(
        app.paths(&format!("session={ACTOR_A}&actor={ACTOR_A}"))
            .await,
        page
    );
    assert_eq!(legacy_count(&app).await, before + 3);
    for uri in ["/api/pages", "/api/files"] {
        let (status, headers, json) = app
            .json(&format!("{uri}?session={ACTOR_A}&actor={ACTOR_B}"))
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}: {json}");
        assert_eq!(error_type(&headers), "ValidationException", "{json}");
        assert!(
            json["message"]
                .as_str()
                .unwrap_or("")
                .starts_with("session と、古い名 actor の値が違う"),
            "{json}"
        );
    }
    let (_, _, json) = app.json(&format!("/api/pages?session={ACTOR_A}")).await;
    let sender = &json["pages"][0]["sender"];
    assert_eq!(sender["session"]["id"], ACTOR_A, "{json}");
    assert_eq!(sender["actor"], sender["session"], "{json}");
}

/// 新着の知らせ（SSE）の `sender` にも、`session` と `actor` の両方が載る。
#[tokio::test]
async fn the_event_carries_both_names() {
    let fake = Fake::start().await;
    let app = App::with_castlist(&fake.url).await;
    let response = app
        .app
        .clone()
        .oneshot(get("/api/events"))
        .await
        .expect("oneshot");
    let mut body = response.into_body();
    app.place("p", "k", "plan", &query(OLD_A), "<p>x</p>").await;
    let json: Value = loop {
        let frame = tokio::time::timeout(Duration::from_secs(5), body.frame())
            .await
            .expect("5 秒で知らせが来ない")
            .expect("流れが切れた")
            .expect("流れの誤り");
        let Ok(data) = frame.into_data() else {
            continue;
        };
        let text = String::from_utf8(data.to_vec()).expect("UTF-8");
        if let Some(v) = text.lines().find_map(|l| l.strip_prefix("data: ")) {
            break serde_json::from_str(v).expect("JSON");
        }
    };
    let expected = json!({ "id": ACTOR_A, "name": NAME_A, "kind": "ai" });
    assert_eq!(json["sender"]["session"], expected, "{json}");
    assert_eq!(json["sender"]["actor"], expected, "{json}");
}

/// 古い名で来た要求は、server.log に `legacy-sender-query` の行を 1 行残す（操作と issuer。ref と id の値は書かない）。
/// 新しい名の要求は、行も数も足さない。
#[test]
fn a_legacy_query_leaves_a_warn_line_and_is_counted() {
    let db = temp_db("legacy");
    let mut server = Server::start_at(&db);
    let id = "019a0000-0000-7000-8000-0000000000cc";
    assert_eq!(server.get(&format!("/api/pages?session={id}")).status, 200);
    assert_eq!(server.get("/healthz").json()["legacySenderQueries"], 0);
    assert_eq!(server.get(&format!("/api/pages?actor={id}")).status, 200);
    assert_eq!(server.get(&format!("/api/files?actor={id}")).status, 200);
    assert_eq!(server.get("/healthz").json()["legacySenderQueries"], 2);
    let log =
        std::fs::read_to_string(db.with_file_name("logs").join("server.log")).unwrap_or_default();
    let lines: Vec<&str> = log
        .lines()
        .filter(|l| l.contains("legacy-sender-query"))
        .collect();
    assert_eq!(lines.len(), 2, "{log}");
    assert!(lines[0].contains(" WARN "), "{}", lines[0]);
    assert!(
        lines[0].contains("operation=ListPages issuer=-"),
        "{}",
        lines[0]
    );
    assert!(
        lines[1].contains("operation=ListFiles issuer=-"),
        "{}",
        lines[1]
    );
    // 行の字（request の span の後）に、id の値は書かない（span の uri は、どの要求の行にも前から付く）。
    assert!(
        !lines.iter().any(|l| l
            .split("legacy-sender-query")
            .nth(1)
            .unwrap_or("")
            .contains(id)),
        "{lines:?}"
    );
    server.stop();
    remove_db(&db);
}
