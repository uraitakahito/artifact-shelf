//! ListPages: ページを探す（`GET /api/pages`）。値の形は定義が見てあるので、ここでは組み合わせとページの印を見る。
use std::sync::Arc;

use artifact_shelf_sdk::error::ListPagesError;
use artifact_shelf_sdk::input::ListPagesInput;
use artifact_shelf_sdk::output::ListPagesOutput;

use crate::db::{Db, Party, Reply};
use crate::errors::{Failure, invalid};
use crate::i18n::text;
use crate::legacy::{self, Legacy};
use crate::record::Record;
use crate::search::{LIMIT, PageQuery};
use crate::token;

const OPERATION: &str = "ListPages";

/// ページの印の頭（ほかの検索の印と分ける）。
const TOKEN_KIND: &str = "pages";

pub async fn list_pages(
    db: Arc<Db>,
    legacy: Legacy,
    input: ListPagesInput,
) -> Result<ListPagesOutput, ListPagesError> {
    let query = query(input, &legacy)?;
    let page = db
        .list(&query)
        .await
        .map_err(|e| Failure::db(OPERATION, e))?;
    let next_token = page
        .more
        .then(|| page.rows.last())
        .flatten()
        .map(|last| token::next(TOKEN_KIND, query.oldest, &last.created_at, last.id));
    let pages = page
        .rows
        .into_iter()
        .map(|row| {
            Record::try_from(row)
                .map(Into::into)
                .map_err(|e| Failure::data(OPERATION, &e))
        })
        .collect::<Result<_, _>>()?;
    Ok(ListPagesOutput { pages, next_token })
}

/// 引数を探す条件にする。
fn query(input: ListPagesInput, legacy: &Legacy) -> Result<PageQuery, ListPagesError> {
    legacy::filter(OPERATION, legacy, old_filter(&input))?;
    // 形（waiting・answered と pm・ceo・review・tpm）は定義が見てある。ceo は pm と同じ相手。
    let reply = input.reply.as_deref().and_then(Reply::parse);
    let on = input.on.as_deref().and_then(Party::parse);
    let reply = match (reply, on) {
        (None, Some(_)) => {
            return Err(invalid(text("pages-on-needs-reply")).into());
        }
        (None, None) => None,
        (Some(reply), on) => Some((reply, on.unwrap_or_default())),
    };
    let oldest = input.sort.as_deref() == Some("createdAt");
    let after = input
        .next_token
        .as_deref()
        .map(|t| token::after(t, TOKEN_KIND, token::Search::Pages, oldest).map_err(invalid))
        .transpose()?;
    Ok(PageQuery {
        project: input.project,
        key: input.key,
        kind: input.kind,
        role: input.role,
        workspace: input.workspace,
        q: input.q,
        reply,
        verdict: input.verdict,
        session: input.session,
        oldest,
        after,
        // 1〜1000 は定義が見てある。
        limit: input.max_results.map_or(LIMIT, i64::from),
    })
}

/// ページの、絞り込みの候補と件数・待ちの数（置き場の全部。絞らない）。画面（lightboard のページの一覧）が使う。
pub async fn get_page_facets(
    db: Arc<Db>,
    _input: artifact_shelf_sdk::input::GetPageFacetsInput,
) -> Result<
    artifact_shelf_sdk::output::GetPageFacetsOutput,
    artifact_shelf_sdk::error::GetPageFacetsError,
> {
    let facets = db
        .facets()
        .await
        .map_err(|e| Failure::db("GetPageFacets", e))?;
    // 添える字（送り手の名・workspace の Key）は、ある時だけ。
    let counts = |list: Vec<crate::facets::Count>| {
        list.into_iter()
            .map(|c| artifact_shelf_sdk::model::FacetCount {
                value: c.value,
                count: c.count,
                note: Some(c.note).filter(|note| !note.is_empty()),
            })
            .collect()
    };
    Ok(artifact_shelf_sdk::output::GetPageFacetsOutput {
        waiting: facets.waiting,
        answered: facets.answered,
        review_waiting: facets.review_waiting,
        escalated: facets.escalated,
        senders: counts(facets.senders),
        roles: counts(facets.roles),
        workspaces: counts(facets.workspaces),
        kinds: counts(facets.kinds),
        keys: counts(facets.keys),
        projects: counts(facets.projects),
        verdicts: counts(facets.verdicts),
    })
}

/// 名指したページを見たレビューのページ（古い順）。画面（lightboard のページの一覧）が使う。
pub async fn list_reviews(
    db: Arc<Db>,
    input: artifact_shelf_sdk::input::ListReviewsInput,
) -> Result<
    artifact_shelf_sdk::output::ListReviewsOutput,
    artifact_shelf_sdk::error::ListReviewsError,
> {
    // 数（1〜200）は定義が見てある。
    let reviews = db
        .reviews_of(&input.target)
        .await
        .map_err(|e| Failure::db("ListReviews", e))?
        .into_iter()
        .map(|r| artifact_shelf_sdk::model::ReviewOf {
            path: crate::pages::page_path(&r.project, &r.key, "review", r.n),
            target: r.target,
            verdict: r.verdict,
        })
        .collect();
    Ok(artifact_shelf_sdk::output::ListReviewsOutput { reviews })
}

/// 一覧の絞りの古い名（生成した層では deprecated。2.0.0 から、あれば断る）。
#[allow(deprecated)]
fn old_filter(input: &ListPagesInput) -> Option<&String> {
    input.actor.as_ref()
}
