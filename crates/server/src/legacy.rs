//! 送り手の古い名（1.1.0 で新旧を並べ、2.0.0 で断る）。置く要求（CreatePage・CreateFile）の古い名 `actorIssuer`・`actorRef`
//! が 1 つでもあれば、何も置かずに 400 で断る（`fieldList` は古い名。訳は新しい名 `sessionIssuer`・`sessionRef` を使うよう言う）。
//! 断る時も、記録に決まった語 `legacy-sender-query` の warn の行を 1 行書き（操作の名と出した物だけ。参照の値は書かない）、
//! 起きてからの数を足す（`/healthz` の `legacySenderQueries`。呼ぶ側に古い名が残っていないかを、断った数で見るため）。
//! 一覧の絞り（ListPages・ListFiles）の古い名 `actor` も、あれば同じく数えて 400 で断る（castlist 5.0.0 と同じ。黙って読み捨てると、
//! 古い呼び手が絞れたと思ってみなの行を読むため）。
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use artifact_shelf_sdk::error::ValidationException;
use artifact_shelf_sdk::model::ValidationExceptionField;

use crate::errors::PutFailure;
use crate::i18n::text;

/// 送り手の古い名で来た要求の数（起きてから。どの handler も同じ物を使う）。
#[derive(Clone, Default)]
pub struct Legacy(Arc<AtomicU64>);

impl Legacy {
    /// 古い名で来た要求を、記録に 1 行書いて数える。
    pub fn note(&self, operation: &str, issuer: Option<&str>) {
        self.0.fetch_add(1, Ordering::Relaxed);
        tracing::warn!(
            "legacy-sender-query operation={operation} issuer={}",
            issuer.unwrap_or("-")
        );
    }

    /// 起きてからの数。
    pub fn count(&self) -> u64 {
        self.0.load(Ordering::Relaxed)
    }
}

/// 見終えた送り手の付随する id（出した物・参照）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SenderQuery {
    pub issuer: String,
    pub r#ref: String,
}

/// 置く要求の、送り手の付随する id の組を見る。古い名（`actor`）が 1 つでもあれば、数えて断る（新しい名と同じ値でも）。
/// 新しい名（`session`）は、片方だけなら断る。
pub fn pair(
    operation: &str,
    legacy: &Legacy,
    session: (Option<&String>, Option<&String>),
    actor: (Option<&String>, Option<&String>),
) -> Result<Option<SenderQuery>, PutFailure> {
    if actor.0.is_some() || actor.1.is_some() {
        legacy.note(operation, actor.0.map(String::as_str));
        let path = if actor.1.is_some() {
            "/actorRef"
        } else {
            "/actorIssuer"
        };
        return Err(PutFailure::Field(text("session-legacy"), path));
    }
    match session {
        (None, None) => Ok(None),
        (Some(issuer), Some(r#ref)) => Ok(Some(SenderQuery {
            issuer: issuer.clone(),
            r#ref: r#ref.clone(),
        })),
        _ => Err(PutFailure::Invalid(text("session-pair"))),
    }
}

/// 一覧の絞りの古い名 `actor` を見る。あれば数えて断る（`session` と並べても、同じ値でも）。
pub fn filter(
    operation: &str,
    legacy: &Legacy,
    actor: Option<&String>,
) -> Result<(), ValidationException> {
    if actor.is_none() {
        return Ok(());
    }
    legacy.note(operation, None);
    let message = text("session-filter-legacy");
    Err(ValidationException {
        field_list: Some(vec![ValidationExceptionField {
            path: "/actor".to_owned(),
            message: message.clone(),
        }]),
        message,
    })
}
