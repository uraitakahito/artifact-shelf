//! ページを置く操作（CreatePage）と、ページの本文を返す手の道（`GET /{project}/{key}/{kind}-{n}.html`。0.8.x の server と同じ URL）。
use std::sync::Arc;

use artifact_shelf_sdk::error::CreatePageError;
use artifact_shelf_sdk::input::CreatePageInput;
use artifact_shelf_sdk::model::{Page, Sender, SessionSummary};
use artifact_shelf_sdk::output::CreatePageOutput;
use artifact_shelf_sdk::server::request::extension::Extension;
use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};

use crate::castlist::Castlist;
use crate::db::{Db, NewPage, NewSender};
use crate::errors::{Failure, PutFailure, internal, reply};
use crate::events::{Events, Note};
use crate::guard::RequestHost;
use crate::i18n::{text, text_with};
use crate::legacy::{self, Legacy, SenderQuery};

/// ページの本文の path。
pub fn page_path(project: &str, key: &str, kind: &str, n: i64) -> String {
    format!("/{project}/{key}/{kind}-{n}.html")
}

/// URL の 1 段になる字（project・key）。形（英数字と `.` `_` `-` で 1〜255 字）は定義が見るので、ここでは `.` と `..` だけを断る。
pub(crate) fn is_dot(s: &str) -> bool {
    s == "." || s == ".."
}

/// URL の 1 段になる字（project・key）の形（本文の道は生成した層を通らないので、ここで見る）。
pub(crate) fn is_segment(s: &str) -> bool {
    (1..=255).contains(&s.len())
        && !is_dot(s)
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// 種類と役割の名の形（本文の道で見る。定義の `Name` と同じ）。
pub(crate) fn is_name(s: &str) -> bool {
    (1..=32).contains(&s.len())
        && s.as_bytes()[0].is_ascii_lowercase()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// `<kind>-<n>.html` を分ける。番号は、頭に 0 の無い 1 以上の数だけ（1 枚に URL は 1 つ）。
pub(crate) fn parse_file(file: &str) -> Option<(&str, i64)> {
    let (kind, n) = file.strip_suffix(".html")?.rsplit_once('-')?;
    let ok = is_name(kind) && !n.starts_with('0') && n.bytes().all(|b| b.is_ascii_digit());
    ok.then(|| n.parse().ok()).flatten().map(|n| (kind, n))
}

/// ページの path（`/<project>/<key>/<kind>-<n>.html`）を、project・Key・種類・番号に分ける。形が違えば None
/// （レビューの見た物で見る）。
pub(crate) fn parse_page_path(path: &str) -> Option<(&str, &str, &str, i64)> {
    let mut parts = path.strip_prefix('/')?.split('/');
    match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(project), Some(key), Some(file), None) if is_segment(project) && is_segment(key) => {
            parse_file(file).map(|(kind, n)| (project, key, kind, n))
        }
        _ => None,
    }
}

/// 見終えた置く引数（ページと file に共通の物）。
pub(crate) struct Checked {
    pub n: Option<i64>,
    pub created_at: Option<String>,
    /// 送り手の付随する id（出した物・参照）。
    pub sender: Option<SenderQuery>,
}

/// 置く引数（ページと file に共通の物）の、定義の形では言えない決まりを見る。合わなければ、その訳。
/// 空の本文は、生成した層が先に断る（`/body` が無い）。付随する id の形（`Issuer`・`SessionRef`）は、定義が見てある。
/// 送り手は新しい名（`session`）の組で受け、古い名（`actor`）が 1 つでもあれば断る（[`legacy::pair`]）。
pub(crate) fn check(
    project: &str,
    key: &str,
    n: Option<&str>,
    created_at: Option<&aws_smithy_types::DateTime>,
    sender: impl FnOnce() -> Result<Option<SenderQuery>, PutFailure>,
) -> Result<Checked, PutFailure> {
    if is_dot(project) || project == "api" {
        return Err(PutFailure::Invalid(text("project-reserved")));
    }
    if is_dot(key) {
        return Err(PutFailure::Invalid(text("key-dots")));
    }
    let n = match n {
        None => None,
        // 形（頭に 0 の無い 18 桁まで）は定義が見てある。
        Some(n) => Some(
            n.parse::<i64>()
                .map_err(|_| PutFailure::Invalid(text("n-positive")))?,
        ),
    };
    let created_at = match created_at {
        None => None,
        Some(t) => Some(self::created_at(t).map_err(PutFailure::Invalid)?),
    };
    let sender = sender()?;
    Ok(Checked {
        n,
        created_at,
        sender,
    })
}

/// 付随する id があれば、足す送り手の行を作る。castlist があれば聞いて答えを入れ（無ければ付随する id だけ）、
/// castlist に登録の無い送り手は 400（欄の path は `/sessionRef`）、聞けなければ 503。書く取引を始める前に呼ぶ
/// （待つ間、書く接続を握らない）。
pub(crate) async fn ask(
    castlist: Option<&Castlist>,
    sender: Option<SenderQuery>,
) -> Result<Option<NewSender>, PutFailure> {
    let Some(SenderQuery {
        issuer,
        r#ref: session_ref,
    }) = sender
    else {
        return Ok(None);
    };
    let answer = match castlist {
        None => None,
        Some(castlist) => match castlist.resolve(&issuer, &session_ref).await {
            Ok(Some(answer)) => Some(answer),
            Ok(None) => {
                // roster が、この文の日本語の字の頭で見分けている（locales/ja/main.ftl の注）。
                return Err(PutFailure::Field(
                    text_with("sender-unregistered", &[("ref", &session_ref)]),
                    "/sessionRef",
                ));
            }
            Err(why) => {
                // 記録には決まった字（頼みの言語で揺れない）、答えには頼みの言語の文。
                tracing::warn!("castlist: {} ref={session_ref}", why.log());
                return Err(PutFailure::Unreachable(why.message()));
            }
        },
    };
    Ok(Some(NewSender {
        issuer,
        session_ref,
        answer,
    }))
}

/// 答えの送り手の欄。
fn sender_output(sender: &NewSender) -> Result<Sender, String> {
    let (session, resolved_at) = match &sender.answer {
        None => (None, None),
        Some(answer) => (
            Some(SessionSummary {
                id: answer.session.id.clone(),
                name: answer.session.name.clone(),
                kind: answer.session.kind.clone(),
            }),
            Some(crate::datetime(&answer.as_of)?),
        ),
    };
    Ok(crate::record::sender_model(
        sender.issuer.clone(),
        sender.session_ref.clone(),
        session,
        resolved_at,
    ))
}

/// 取り込みの時刻を、残す字（UTC・ミリ秒まで・24 字）にする。ミリ秒より細かい時刻と、0001〜9999 年の外は断る
/// （0000 年は生成した層が断る。答えの時刻に書けないため）。
fn created_at(t: &aws_smithy_types::DateTime) -> Result<String, String> {
    stamp_of("createdAt", t)
}

/// 呼ぶ側が書いた時刻（欄の名は `name`）を、残す字（UTC・ミリ秒まで・24 字）にする。ミリ秒より細かい時刻と、
/// 0001〜9999 年の外は断る（切って残すと、書いた時刻が替わる）。
fn stamp_of(name: &str, t: &aws_smithy_types::DateTime) -> Result<String, String> {
    if !t.subsec_nanos().is_multiple_of(1_000_000) {
        return Err(text_with("time-milliseconds", &[("name", &name)]));
    }
    time::OffsetDateTime::from_unix_timestamp_nanos(t.as_nanos())
        .ok()
        .filter(|t| (1..=9999).contains(&t.year()))
        .map(crate::db::stamp)
        .ok_or_else(|| text_with("time-range", &[("name", &name)]))
}

/// 送り手の古い名の組（生成した層では deprecated。2.0.0 から、あれば断る）。
#[allow(deprecated)]
fn old_sender(input: &CreatePageInput) -> (Option<&String>, Option<&String>) {
    (input.actor_issuer.as_ref(), input.actor_ref.as_ref())
}

/// ページを 1 枚置く。
/// 検査の順: 引数（400）→ 付随する id（400）→ castlist（400・503）→ DB。
pub async fn create_page(
    db: Arc<Db>,
    castlist: Option<Castlist>,
    legacy: Legacy,
    events: Events,
    input: CreatePageInput,
    Extension(RequestHost(host)): Extension<RequestHost>,
) -> Result<CreatePageOutput, CreatePageError> {
    let Checked {
        n,
        created_at,
        sender,
    } = check(
        &input.project,
        &input.key,
        input.n.as_deref(),
        input.created_at.as_ref(),
        || {
            legacy::pair(
                "CreatePage",
                &legacy,
                (input.session_issuer.as_ref(), input.session_ref.as_ref()),
                old_sender(&input),
            )
        },
    )?;
    let sender = ask(castlist.as_ref(), sender).await?;
    let workspace = input.workspace.as_deref().unwrap_or("");
    let body = input.body.as_ref();
    let html = String::from_utf8_lossy(body);
    let (title, plain) = (crate::text::title(&html), crate::text::plain(&html));
    let placed = db
        .put_page(&NewPage {
            project: &input.project,
            key: &input.key,
            kind: &input.kind,
            role: &input.role,
            workspace,
            title: &title,
            text: &plain,
            body,
            n,
            created_at: created_at.as_deref(),
            sender: sender.as_ref(),
        })
        .await
        .map_err(|e| PutFailure::write("CreatePage", e, &text("conflict-number")))?;
    let path = page_path(&input.project, &input.key, &input.kind, placed.n);
    tracing::info!(
        "put {path} role={} workspace={workspace} size={}",
        input.role,
        placed.size
    );
    let created_at = crate::datetime(&placed.created_at)
        .map_err(|e| PutFailure::Internal(internal("CreatePage", &e)))?;
    let sender = sender
        .as_ref()
        .map(sender_output)
        .transpose()
        .map_err(|e| PutFailure::Internal(internal("CreatePage", &e)))?;
    // 置いたページの記録（一覧の行と同じ形。置いた時は、返事・判定・見た物の欄は無い）を知らせ、url を足して答える。
    let page = Page {
        workspace: workspace.to_owned(),
        project: input.project,
        key: input.key,
        kind: input.kind,
        n: placed.n.to_string(),
        title,
        role: input.role,
        created_at,
        size: placed.size,
        path,
        sender,
        asked_at: None,
        answered_at: None,
        waits_on: None,
        verdict: None,
        targets: None,
    };
    events.send(Note::Page(page.clone()));
    let url = format!("http://{host}{}", page.path);
    Ok(CreatePageOutput {
        project: page.project,
        key: page.key,
        kind: page.kind,
        n: page.n,
        title: page.title,
        role: page.role,
        workspace: page.workspace,
        created_at: page.created_at,
        size: page.size,
        path: page.path,
        sender: page.sender,
        location: url.clone(),
        url,
    })
}

/// ページの本文を、置いたままの byte で返す。
pub async fn show(
    State(db): State<Arc<Db>>,
    Path((project, key, file)): Path<(String, String, String)>,
) -> Response {
    let Some((kind, n)) = parse_file(&file).filter(|_| is_segment(&project) && is_segment(&key))
    else {
        return not_found();
    };
    match db.body(&project, &key, kind, n).await {
        Ok(Some(body)) => (
            [
                (header::CONTENT_TYPE, "text/html; charset=utf-8"),
                // 隔てた枠として出す。ページの中の script は動くが、置き場の名で API を呼べない。
                (header::CONTENT_SECURITY_POLICY, "sandbox allow-scripts"),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            ],
            body,
        )
            .into_response(),
        Ok(None) => match db.removed_at(&project, &key, kind, n).await {
            Ok(Some(at)) => reply(
                StatusCode::GONE,
                "Gone",
                &text_with("page-gone", &[("at", &at)]),
            ),
            Ok(None) => not_found(),
            Err(e) => Failure::db("page", e).reply(),
        },
        Err(e) => Failure::db("page", e).reply(),
    }
}

fn not_found() -> Response {
    reply(StatusCode::NOT_FOUND, "NotFound", &text("page-not-found"))
}
