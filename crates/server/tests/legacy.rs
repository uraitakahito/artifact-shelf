//! 送り手の新しい名（`sessionIssuer`・`sessionRef`・絞りの `session`）と、古い名（`actorIssuer`・`actorRef`・絞りの
//! `actor`）。1.1.0 は両方を受けた。2.0.0 は、置く要求（CreatePage・CreateFile）に古い名が 1 つでもあれば 400 で断り
//! （何も置かず、castlist にも聞かない）、断った要求を数えて（`/healthz` の `legacySenderQueries`）server.log に
//! `legacy-sender-query` の行を書く。一覧の絞り（ListPages・ListFiles）の `actor` も、同じく 400 で断って数える。答えと新着の
//! 知らせの `sender` は `session` だけを載せる（古い名 `actor` は落とした）。pagetray 4.0.0 と同じ決まり。
mod common;

use std::time::Duration;

use axum::http::StatusCode;
use common::castlist::{Fake, NAME_A, SESSION_A};
use common::server::Server;
use common::{App, PNG, error_type, get, pages_uri, remove_db, temp_db};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

const SE: &str = "role=software-engineer&workspace=workspace:1";
const NEW_A: &str = "sessionIssuer=tpm&sessionRef=claude.session%3Aa";
const OLD_A: &str = "actorIssuer=tpm&actorRef=claude.session%3Aa";
const REFUSED: &str =
    "古い名 actorIssuer・actorRef は、2.0.0 から受けない。sessionIssuer と sessionRef を使う";
const FILTER_REFUSED: &str = "古い名 actor は、2.0.0 から受けない。session を使う";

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

/// 新しい名で置けば、答えの `sender` は `session` だけを持つ（古い名 `actor` は無い）。一覧の行と file も同じ。数は足さない。
#[tokio::test]
async fn the_new_names_place_a_sender_without_the_old_field() {
    let fake = Fake::start().await;
    let app = App::with_castlist(&fake.url).await;
    let (status, _, json) = app.put("p", "k", "plan", &query(NEW_A), "<p>x</p>").await;
    assert_eq!(status, StatusCode::CREATED, "{json}");
    assert_eq!(json["sender"]["ref"], "claude.session:a", "{json}");
    assert_eq!(json["sender"]["session"]["id"], SESSION_A, "{json}");
    assert!(json["sender"].get("actor").is_none(), "{json}");
    let (status, _, json) = app
        .put_file(
            "p",
            "k",
            &format!("{}&name=a.png", query(NEW_A)),
            Some("image/png"),
            PNG,
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{json}");
    assert_eq!(json["sender"]["session"]["name"], NAME_A, "{json}");
    assert!(json["sender"].get("actor").is_none(), "{json}");
    let (_, _, json) = app.json("/api/pages").await;
    let sender = &json["pages"][0]["sender"];
    assert_eq!(sender["session"]["name"], NAME_A, "{json}");
    assert!(sender.get("actor").is_none(), "{json}");
    assert_eq!(legacy_count(&app).await, 0);
}

/// 古い名が 1 つでもあれば（古い名だけ・新しい名と同じ値で並べても・片方だけでも）、ページも file も 400
/// `ValidationException` で、`fieldList` の path は古い名（`actorRef` があれば `/actorRef`、無ければ `/actorIssuer`）。
/// 何も置かず、castlist にも聞かない。断った要求は、みな数える。
#[tokio::test]
async fn any_old_name_is_refused_without_placing_anything() {
    let fake = Fake::start().await;
    let app = App::with_castlist(&fake.url).await;
    let cases = [
        (OLD_A.to_owned(), "/actorRef"),
        (format!("{NEW_A}&{OLD_A}"), "/actorRef"),
        ("actorRef=claude.session%3Aa".to_owned(), "/actorRef"),
        ("actorIssuer=tpm".to_owned(), "/actorIssuer"),
        (format!("{NEW_A}&actorIssuer=tpm"), "/actorIssuer"),
    ];
    let mut refused = 0;
    for (sender, path) in &cases {
        let page = app.put("p", "k", "plan", &query(sender), "<p>x</p>").await;
        let file = app
            .put_file(
                "p",
                "k",
                &format!("{}&name=a.png", query(sender)),
                Some("image/png"),
                PNG,
            )
            .await;
        for (status, headers, json) in [page, file] {
            assert_eq!(status, StatusCode::BAD_REQUEST, "{sender}: {json}");
            assert_eq!(error_type(&headers), "ValidationException", "{json}");
            assert_eq!(json["message"], REFUSED, "{sender}: {json}");
            assert_eq!(json["fieldList"][0]["path"], *path, "{sender}: {json}");
            assert_eq!(json["fieldList"][0]["message"], REFUSED, "{sender}: {json}");
            refused += 1;
        }
        assert_eq!(legacy_count(&app).await, refused, "{sender}");
    }
    assert!(fake.requests().is_empty());
    assert_eq!(app.count("pages").await, 0);
    assert_eq!(app.count("files").await, 0);
    assert_eq!(app.count("senders").await, 0);
}

/// 一覧の絞りの古い名 `actor` は、あれば 400 で断って数える（`session` と並べても、同じ値でも）。`fieldList` は `/actor`。
/// `session` は今までどおり絞る。
#[tokio::test]
async fn the_old_list_filter_is_refused_and_counted() {
    let fake = Fake::start().await;
    let app = App::with_castlist(&fake.url).await;
    app.place("p", "k", "plan", &query(NEW_A), "<p>x</p>").await;
    app.place("p", "k", "brief", SE, "<p>x</p>").await;
    app.place_file(
        "p",
        "k",
        &format!("{}&name=a.png", query(NEW_A)),
        "image/png",
        PNG,
    )
    .await;
    let other = "019a0000-0000-7000-8000-0000000000ff";
    let mut refused = 0;
    for list in ["/api/pages", "/api/files"] {
        for filter in [
            format!("actor={other}"),
            format!("actor={SESSION_A}"),
            format!("session={SESSION_A}&actor={SESSION_A}"),
            format!("session={SESSION_A}&actor={other}"),
        ] {
            let (status, _, json) = app.json(&format!("{list}?{filter}")).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{list}?{filter}: {json}");
            assert_eq!(json["fieldList"][0]["path"], "/actor", "{json}");
            assert_eq!(json["fieldList"][0]["message"], FILTER_REFUSED, "{json}");
            refused += 1;
            assert_eq!(legacy_count(&app).await, refused, "{list}?{filter}");
        }
    }
    assert_eq!(
        app.paths(&format!("session={SESSION_A}")).await,
        ["/p/k/plan-1.html"]
    );
    assert_eq!(
        app.file_paths(&format!("session={SESSION_A}")).await,
        ["/p/k/files/a-1.png"]
    );
    assert_eq!(legacy_count(&app).await, refused);
}

/// 新着の知らせ（SSE）の `sender` も、`session` だけを載せる。
#[tokio::test]
async fn the_event_carries_only_the_session() {
    let fake = Fake::start().await;
    let app = App::with_castlist(&fake.url).await;
    let response = app
        .app
        .clone()
        .oneshot(get("/api/events"))
        .await
        .expect("oneshot");
    let mut body = response.into_body();
    app.place("p", "k", "plan", &query(NEW_A), "<p>x</p>").await;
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
    let expected = json!({ "id": SESSION_A, "name": NAME_A, "kind": "ai" });
    assert_eq!(json["sender"]["session"], expected, "{json}");
    assert!(json["sender"].get("actor").is_none(), "{json}");
}

/// 古い名で来て断った要求は、server.log に `legacy-sender-query` の行を 1 行残す（操作と issuer。ref の値は書かない）。
/// 一覧の絞りの `actor` も同じ（issuer は無いので `-`）。新しい名の要求は、行も数も足さない。
#[test]
fn a_legacy_query_leaves_a_warn_line_and_is_counted() {
    let db = temp_db("legacy");
    let mut server = Server::start_at(&db);
    let put = |sender: &str| {
        server
            .post(
                &pages_uri("p", "k", "plan", &query(sender)),
                "text/html",
                b"<p>x</p>",
            )
            .status
    };
    assert_eq!(put(NEW_A), 201);
    assert_eq!(server.get("/healthz").json()["legacySenderQueries"], 0);
    assert_eq!(put(OLD_A), 400);
    assert_eq!(server.get("/healthz").json()["legacySenderQueries"], 1);
    let id = "019a0000-0000-7000-8000-0000000000cc";
    assert_eq!(server.get(&format!("/api/pages?actor={id}")).status, 400);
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
        lines[0].contains("operation=CreatePage issuer=tpm"),
        "{}",
        lines[0]
    );
    // 行の字（request の span の後）に、ref の値は書かない（span の uri は、どの要求の行にも前から付く）。
    let after = lines[0].split("legacy-sender-query").nth(1).unwrap_or("");
    assert!(!after.contains("claude.session"), "{}", lines[0]);
    assert!(lines[1].contains(" WARN "), "{}", lines[1]);
    assert!(
        lines[1].contains("operation=ListPages issuer=-"),
        "{}",
        lines[1]
    );
    server.stop();
    remove_db(&db);
}
