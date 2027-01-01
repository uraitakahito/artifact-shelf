//! DB のページの行（[`crate::db::PageRow`]）を、答えのページの記録にする（ListPages の行と、SetReplyState・AddReviewMarks の答えで同じ形）。
//! 返事・判定・見た物・送り手の欄は、ある時だけ（HUMAN の待ちに `waitsOn` は無い）。
//! file の行（[`crate::db::FileRow`]）も同じく、ListFiles の行と CreateFile の答えで同じ形にする（[`FileRecord`]）。
use artifact_shelf_sdk::model::{File, Page, Sender, SessionSummary};
use artifact_shelf_sdk::output::{AddReviewMarksOutput, CreateFileOutput, SetReplyStateOutput};
use aws_smithy_types::DateTime;

use crate::datetime;
use crate::db::{FileRow, PageRow};
use crate::files::file_path;
use crate::pages::page_path;

/// 送り手の列（senders を left join した物）を、答えの送り手の欄にする。付随する id が無ければ無い。
/// castlist の答え（セッションと答えた時刻）は、ある時だけ。
fn sender(
    issuer: Option<String>,
    r#ref: Option<String>,
    session: (Option<String>, Option<String>, Option<String>),
    resolved_at: Option<&str>,
) -> Result<Option<Sender>, String> {
    let (Some(issuer), Some(r#ref)) = (issuer, r#ref) else {
        return Ok(None);
    };
    let session = match session {
        (Some(id), Some(name), Some(kind)) => Some(SessionSummary { id, name, kind }),
        _ => None,
    };
    let resolved_at = session.as_ref().and(resolved_at.map(datetime).transpose()?);
    Ok(Some(sender_model(issuer, r#ref, session, resolved_at)))
}

/// 答えの送り手の欄。castlist の答えは `session` に載せる（古い名 `actor` は 2.0.0 で落とした）。
pub(crate) fn sender_model(
    issuer: String,
    r#ref: String,
    session: Option<SessionSummary>,
    resolved_at: Option<DateTime>,
) -> Sender {
    Sender {
        issuer,
        r#ref,
        session,
        resolved_at,
    }
}

/// 答えのページの記録の欄。直せなければ（DB の時刻が読めない）、その訳の字。
#[derive(Clone)]
pub struct Record {
    project: String,
    key: String,
    kind: String,
    n: String,
    title: String,
    role: String,
    workspace: String,
    created_at: DateTime,
    size: i64,
    path: String,
    sender: Option<Sender>,
    asked_at: Option<DateTime>,
    answered_at: Option<DateTime>,
    waits_on: Option<String>,
    verdict: Option<String>,
    targets: Option<Vec<String>>,
}

impl TryFrom<PageRow> for Record {
    type Error = String;

    fn try_from(r: PageRow) -> Result<Self, String> {
        let time = |t: Option<&str>| t.map(datetime).transpose();
        let sender = sender(
            r.session_issuer,
            r.session_ref,
            (r.session_id, r.session_name, r.session_kind),
            r.resolved_at.as_deref(),
        )?;
        Ok(Self {
            path: page_path(&r.project, &r.key, &r.kind, r.n),
            created_at: datetime(&r.created_at)?,
            asked_at: time(r.asked_at.as_deref())?,
            answered_at: time(r.answered_at.as_deref())?,
            project: r.project,
            key: r.key,
            kind: r.kind,
            n: r.n.to_string(),
            title: r.title,
            role: r.role,
            workspace: r.workspace,
            size: r.size,
            sender,
            waits_on: r.waits_on,
            verdict: r.verdict,
            targets: r
                .targets
                .filter(|t| !t.is_empty())
                .map(|t| t.split('\n').map(str::to_owned).collect()),
        })
    }
}

/// 記録を、定義の同じ欄を持つ形（一覧の行と、返事・印の答え）にする。
macro_rules! from_record {
    ($($ty:ty),*) => {$(
        impl From<Record> for $ty {
            fn from(r: Record) -> Self {
                Self {
                    project: r.project,
                    key: r.key,
                    kind: r.kind,
                    n: r.n,
                    title: r.title,
                    role: r.role,
                    workspace: r.workspace,
                    created_at: r.created_at,
                    size: r.size,
                    path: r.path,
                    sender: r.sender,
                    asked_at: r.asked_at,
                    answered_at: r.answered_at,
                    waits_on: r.waits_on,
                    verdict: r.verdict,
                    targets: r.targets,
                }
            }
        }
    )*};
}

from_record!(Page, SetReplyStateOutput, AddReviewMarksOutput);

/// 答えの file の記録の欄。直せなければ（DB の時刻が読めない）、その訳の字。
#[derive(Clone)]
pub struct FileRecord {
    project: String,
    key: String,
    name: String,
    ext: String,
    n: String,
    content_type: String,
    size: i64,
    sha256: String,
    role: String,
    workspace: String,
    created_at: DateTime,
    path: String,
    sender: Option<Sender>,
    shrunk_at: Option<DateTime>,
    original_size: Option<i64>,
    original_sha256: Option<String>,
    original_type: Option<String>,
}

impl TryFrom<FileRow> for FileRecord {
    type Error = String;

    fn try_from(r: FileRow) -> Result<Self, String> {
        Ok(Self {
            path: file_path(&r.project, &r.key, &r.name, &r.ext, r.n),
            created_at: datetime(&r.created_at)?,
            sender: sender(
                r.session_issuer,
                r.session_ref,
                (r.session_id, r.session_name, r.session_kind),
                r.resolved_at.as_deref(),
            )?,
            shrunk_at: r.shrunk_at.as_deref().map(datetime).transpose()?,
            original_size: r.original_size,
            original_sha256: r.original_sha256,
            original_type: r.original_type,
            project: r.project,
            key: r.key,
            name: r.name,
            ext: r.ext,
            n: r.n.to_string(),
            content_type: r.content_type,
            size: r.size,
            sha256: r.sha256,
            role: r.role,
            workspace: r.workspace,
        })
    }
}

impl FileRecord {
    /// この server の中の path（`/<project>/<key>/files/<語>-<n>.<拡張子>`）。
    pub fn path(&self) -> &str {
        &self.path
    }

    /// 置いた答え（要求の `Host` で組んだ `url` と、同じ字の `Location`）。
    pub fn created(self, url: String) -> CreateFileOutput {
        CreateFileOutput {
            project: self.project,
            key: self.key,
            name: self.name,
            ext: self.ext,
            n: self.n,
            r#type: self.content_type,
            size: self.size,
            sha256: self.sha256,
            role: self.role,
            workspace: self.workspace,
            created_at: self.created_at,
            path: self.path,
            sender: self.sender,
            shrunk_at: self.shrunk_at,
            original_size: self.original_size,
            original_sha256: self.original_sha256,
            original_type: self.original_type,
            location: url.clone(),
            url,
        }
    }
}

impl From<FileRecord> for File {
    fn from(r: FileRecord) -> Self {
        Self {
            project: r.project,
            key: r.key,
            name: r.name,
            ext: r.ext,
            n: r.n,
            r#type: r.content_type,
            size: r.size,
            sha256: r.sha256,
            role: r.role,
            workspace: r.workspace,
            created_at: r.created_at,
            path: r.path,
            sender: r.sender,
            shrunk_at: r.shrunk_at,
            original_size: r.original_size,
            original_sha256: r.original_sha256,
            original_type: r.original_type,
        }
    }
}
