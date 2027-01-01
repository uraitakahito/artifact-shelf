# DB の作り {#db}

置き場は、ページと file を SQLite の file 1 つに持つ（置き場所は [動かす](https://uraitakahito.github.io/artifact-shelf/run.html) の表の「DB」）。このページは、その中の表・列・一意と索引と、表どうしの結びを書く。想定読者: migration の SQL を変更する人、DB の [バックアップ](https://uraitakahito.github.io/artifact-shelf/run.html#db-のバックアップを取る) を `sqlite3` で調べる人。

- **表を作るのは `crates/server/migrations/` の SQL**: サーバーが起きる時に、まだ当てていない物を当てる。当てた SQL は変えず、次の番号の file を足す（[開発](https://uraitakahito.github.io/artifact-shelf/development.html) の「当てた移行の SQL は変えない」）。[](source:migrations)
- **このページと本物の DB は、試験が突き合わせる**: `crates/server/tests/schema_doc.rs` が、移行を当てた DB の表・列・型・空を許すか・主キーと一意と索引を、このページの元（`docs/figures/db.ja.archify.md` と英語の `db.en.archify.md`、ERD の `db-erd.ja.json`・`db-erd.en.json`）と比べる。表や列を変えたら、同じ PR で元を直し、描き直す。試験が読むので、表ごとのパネルの形（見出し・列の表・「主キー:」「一意:」「索引:」の行）は崩さない。[](source:schema-doc)
- どの表も `strict`（列の型に合わない値は入らない）。時刻はみな UTC の ISO の形の字（`2026-11-21T12:34:56.789Z`）。

@meta locale=ja feedback_links=false
@answer scope="artifact-shelf の DB（SQLite）。移行は `crates/server/migrations/` の SQL を当てた後。本の目次は https://uraitakahito.github.io/artifact-shelf/"
@source migrations title="crates/server/migrations/（表を作る SQL）" url=https://github.com/uraitakahito/artifact-shelf/tree/main/crates/server/migrations
@source schema-doc title="crates/server/tests/schema_doc.rs（このページと本物の DB を突き合わせる試験）" url=https://github.com/uraitakahito/artifact-shelf/blob/main/crates/server/tests/schema_doc.rs
@source db-rs title="crates/server/src/db.rs（接続・移行・SQL）" url=https://github.com/uraitakahito/artifact-shelf/blob/main/crates/server/src/db.rs

## 表どうしの結び {#relations}

@diagram erd id=db-erd source=db-erd.ja.json title="artifact-shelf の表"

@steps id=tables-walk
| step-pages | pages | 置かれたページ 1 枚が 1 行。列は「pages — ページ」のパネル。 | db-erd | pages |
| step-pages-fts | pages_fts | ページの全文の索引。`rowid` が `pages.id`。 | db-erd | pages_fts |
| step-removed | removed | 消したページの番号。`410` を返すために残す。 | db-erd | removed |
| step-files | files | ページから参照する file 1 つが 1 行。 | db-erd | files |
| step-files-removed | files_removed | 消した file の番号。 | db-erd | files_removed |
| step-file-shrinks | file_shrinks | 置き場が縮めた file の元の値と、縮めない訳。file を消すと一緒に消える。 | db-erd | file_shrinks |
| step-senders | senders | 送り手。足すだけの表。 | db-erd | senders |
| step-page-targets | page_targets | レビューのページが見た物。ページを消すと一緒に消える。 | db-erd | page_targets |

図: 実線は外部キーか `rowid` で結ぶ所、点線は同じ値（project・Key など）で結ぶだけの所。表を押すと列や結びを見られ、結びをたどる・名で探す・拡大と縮小・明るい色と暗い色の切り替えができる（操作の言葉は英語）。

**外部キーは 4 つだけ**: `pages.sender_id` と `files.sender_id` が `senders.id` を指す（`on delete restrict on update restrict`。pagetray 0.6.0 から）。`page_targets.page_id` が `pages.id` を指す（`on delete cascade on update restrict`。ページを消すと、見た物の行も消える。pagetray 0.8.0 から）。`file_shrinks.file_id` が `files.id` を指す（`on delete cascade on update restrict`。file を消すと、縮めの行も消える。2.3.0 から）。ほかの表どうしは、同じ値（project・Key など）で結ぶだけで、結びは `crates/server/src/db.rs` の SQL が守る。[](source:db-rs)

- **接続ごとの決まり**: `Db::open` が、読む接続にも書く接続にも `PRAGMA foreign_keys = ON` と `PRAGMA recursive_triggers = ON` を付ける（SQLite では、どちらも接続ごとに効く）。移行を当てた後に `PRAGMA foreign_key_check` を流し、合わない行が 1 つでもあれば、サーバーは起きない。
- **送り手**: ページや file を置く時に、呼ぶ側が付随する id を書けば、`senders` に 1 行足し、その行から指す（同じ取引）。`senders` は足すだけの表で、書き換えも消しも trigger が断る。ページや file を消しても、送り手の行は残る。
- **番号**: ページの番号は、`pages` と `removed` の両方の、同じ project・Key・種類の番号の最大 ＋ 1。file も同じく、`files` と `files_removed` から取る。だから消した番号は 2 度使わない。書く接続は 1 本なので、番号を取る所は 1 列に並ぶ。
- **消す**: 1 つの取引で、番号を `removed`（file は `files_removed`）に写し、`pages_fts` と `pages`（file は `files`）の行を消す。本文は残さない。
- **ページと file**: ページの本文は file を path（`files/<語>-<n>.<拡張子>`）で参照するだけで、DB の中では結ばない。片方を消しても、もう片方は残る。
- **メッセージの記録の表は無い**: pagetray の 1.1.0〜2.1.1 が持った表 `messages`（移行 0002）は、移行 0003 が外す（中の行も消える。メッセージの記録は pagetray に残す）。記録が指していた `senders` の行は残る。

## `pages` — ページ {#pages}

置かれたページ 1 枚が 1 行。置き直すと、別の番号の別の行になる。置いた後に書き換わるのは、返事の状態の 3 つの列（`asked_at`・`answered_at`・`waits_on`）と、レビューの判定（`verdict`）だけ。

| 列 | 型 | 空 | 意味 |
|---|---|---|---|
| `id` | integer | 不可 | 行の番号。`pages_fts` の `rowid` と同じ |
| `project` | text | 不可 | project の名（URL の 1 段目） |
| `key` | text | 不可 | Key（URL の 2 段目） |
| `kind` | text | 不可 | 種類の名 |
| `n` | integer | 不可 | 番号（project・Key・種類ごとに 1 から） |
| `title` | text | 不可 | 本文の `<title>` から取った題 |
| `role` | text | 不可 | 置いた人の役割（わからなければ `unknown`） |
| `workspace` | text | 不可 | 置いた人の workspace の ID（わからなければ空の字） |
| `created_at` | text | 不可 | 置いた時刻 |
| `body` | blob | 不可 | 本文。置かれた HTML をそのまま |
| `asked_at` | text | 可 | 返事待ちにした時刻。返事を求めていなければ空（pagetray 0.5.0 から） |
| `answered_at` | text | 可 | 答えた時刻。まだ答えていなければ空（pagetray 0.5.0 から） |
| `sender_id` | integer | 可 | 送り手（`senders.id`）。付随する id を書かずに置いたページと、pagetray 0.6.0 より前に置かれたページは空 |
| `waits_on` | text | 可 | 誰の返事を待つか（`review`・`tpm`）。空は HUMAN（pagetray 0.8.0 から。前からあるページは空） |
| `verdict` | text | 可 | レビューの判定（`approve`・`concerns`・`reject`・`not-assessed`）。書いていなければ空（pagetray 0.8.0 から） |

- 主キー: `(id)`
- 一意: `(project, key, kind, n)`
- 索引: `pages_created` `(created_at)`
- 索引: `pages_waiting` `(asked_at)`
- 索引: `pages_sender` `(sender_id)`
- `pages_waiting` は、返事待ち（`asked_at` があり、`answered_at` が空）の行だけの索引。
- 書く所: `Db::put_page`・`Db::set_reply`（返事の状態だけ）・`Db::add_marks`（判定だけ）。読む所: `Db::body`・`Db::list`・`Db::facets`。消す所: `Db::remove`。
- **返事の状態**: `asked_at` も `answered_at` も空なら、返事を求めていないページ。`asked_at` があり `answered_at` が空なら返事待ち。`answered_at` があれば答えた。pagetray 0.5.0 より前に置かれたページは、どちらも空。誰の返事かは `waits_on` で読み、「返事待ち」「答えた」の数と絞り込み（`on` の無い `reply`）は、`waits_on` が空（HUMAN）の行だけを見る。
- `waits_on`・`verdict` は、SQL の `check` で上の名だけを受ける。

## `pages_fts` — 全文の索引 {#pages_fts}

[全文の索引](https://uraitakahito.github.io/artifact-shelf/glossary.html)（SQLite の FTS5 の仮想の表）。`tokenize='trigram'` で字を 3 字ずつに切るので、日本語の語も引ける。ページ 1 枚が 1 行で、`rowid` が `pages.id`。

| 列 | 型 | 空 | 意味 |
|---|---|---|---|
| `title` | — | 可 | `pages.title` の写し |
| `text` | — | 可 | 本文から tag・script・style を除いた字（`crates/server/src/text.rs`）。本文そのものは持たない |

- 書く所: `Db::put_page`（`pages` と同じ取引）。読む所: `Db::list`（探す語が 3 字以上なら索引で引き、短い語があれば端から見る）。消す所: `Db::remove`。
- FTS5 が、中身を持つ影の表（`pages_fts_data`・`pages_fts_idx`・`pages_fts_content`・`pages_fts_docsize`・`pages_fts_config`）を作る。手で触らない。

## `removed` — 消したページの番号 {#removed}

消したページ 1 枚が 1 行。本文は持たない。同じ番号を 2 度使わない（古い URL が別のページを指さない）ためと、消したページの URL に `410` を返すため。

| 列 | 型 | 空 | 意味 |
|---|---|---|---|
| `project` | text | 不可 | 消したページの project |
| `key` | text | 不可 | 消したページの Key |
| `kind` | text | 不可 | 消したページの種類 |
| `n` | integer | 不可 | 消したページの番号 |
| `removed_at` | text | 不可 | 消した時刻 |

- 主キー: `(project, key, kind, n)`
- 書く所: `Db::remove`。読む所: `Db::put_page`（番号を決める時・取り込みで名指された番号を断る時）・`Db::removed_at`（`410` を返す時）。

## `files` — file {#files}

ページから参照する file（画像・PDF・字の file）1 つが 1 行。置き直すと、別の番号の別の行になる。

| 列 | 型 | 空 | 意味 |
|---|---|---|---|
| `id` | integer | 不可 | 行の番号 |
| `project` | text | 不可 | project の名（URL の 1 段目） |
| `key` | text | 不可 | Key（URL の 2 段目） |
| `name` | text | 不可 | 名の語（拡張子と番号を除いた所） |
| `ext` | text | 不可 | 拡張子（受ける物の一覧は `crates/api` が持つ） |
| `n` | integer | 不可 | 番号（project・Key・名・拡張子ごとに 1 から） |
| `type` | text | 不可 | 返す時の `Content-Type`（拡張子から決まる） |
| `size` | integer | 不可 | byte の数 |
| `sha256` | text | 不可 | 中身の SHA-256（16 進の小文字） |
| `role` | text | 不可 | 置いた人の役割（わからなければ `unknown`） |
| `workspace` | text | 不可 | 置いた人の workspace の ID（わからなければ空の字） |
| `created_at` | text | 不可 | 置いた時刻 |
| `body` | blob | 不可 | 中身をそのまま |
| `sender_id` | integer | 可 | 送り手（`senders.id`）。付随する id を書かずに置いた file・pagetray の 2.0.0 より前に、その画面から上げた file・pagetray 0.6.0 より前に置かれた file は空 |

- 主キー: `(id)`
- 一意: `(project, key, name, ext, n)`
- 索引: `files_created` `(created_at)`
- 索引: `files_sender` `(sender_id)`
- 索引: `files_shrinkable` `(created_at, size)`
- 書く所: `Db::put_file`・`Db::swap_shrunk`（縮めた中身に差し替える）・`Db::unshrink_from`（書き戻す）。読む所: `Db::file_body`・`Db::list_files`・`Db::shrink_pending`・`Db::shrink_candidates`・`Db::shrink_body`。消す所: `Db::remove_files`。
- **縮める（2.3.0 から）**: 置いて日のたった png・jpg は、置き場が WebP に縮め、`body`・`size`・`sha256`・`type` を縮めた物に替える（名・番号は替えない。元の値は `file_shrinks`）。索引 `files_shrinkable` は `ext in ('png', 'jpg', 'jpeg')` の行だけの索引で、縮めの候補の件数と大きさの合計を、`body` を読まずに引く。

## `files_removed` — 消した file の番号 {#files_removed}

消した file 1 つが 1 行。中身は持たない。`removed` と同じ訳で残す。

| 列 | 型 | 空 | 意味 |
|---|---|---|---|
| `project` | text | 不可 | 消した file の project |
| `key` | text | 不可 | 消した file の Key |
| `name` | text | 不可 | 消した file の名の語 |
| `ext` | text | 不可 | 消した file の拡張子 |
| `n` | integer | 不可 | 消した file の番号 |
| `removed_at` | text | 不可 | 消した時刻 |

- 主キー: `(project, key, name, ext, n)`
- 書く所: `Db::remove_files`。読む所: `Db::put_file`・`Db::file_removed_at`。

## `file_shrinks` — 縮めの記録 {#file_shrinks}

置き場が縮めた file か、縮めずに二度と見ない file 1 つが 1 行（2.3.0 から。移行 0005）。`files` に列を足さず別の表にしたのは、足した列が `body`（大きな blob）の後ろに並び、一覧を読むたびに `body` を読み通すことになるため。

| 列 | 型 | 空 | 意味 |
|---|---|---|---|
| `file_id` | integer | 不可 | 縮めた・飛ばした file（`files.id`） |
| `shrunk_at` | text | 可 | 縮めた時刻。飛ばした行は空 |
| `original_size` | integer | 可 | 縮める前の byte の数（取り込みで分からなければ空） |
| `original_sha256` | text | 可 | 縮める前の SHA-256（同じ） |
| `original_type` | text | 可 | 縮める前の `Content-Type`（同じ） |
| `skip` | text | 可 | 縮めずに二度と見ない訳（`large`・`animated`・`bigger`・`failed`・`restored`）。縮めた行は空 |

- 主キー: `(file_id)`
- 書く所: `Db::swap_shrunk`（縮めた時。`files` の差し替えと同じ取引）・`Db::skip_shrink`・`Db::put_file`（縮めた物として取り込んだ時）・`Db::unshrink_from`（書き戻した時。`restored` にする）。読む所: `Db::list_files`・`Db::file_body`・`Db::shrink_totals`。消す所: file を消すと、外部キーの `on delete cascade` で一緒に消える。
- `shrunk_at` と `skip` は、どちらか 1 つだけが入る（check）。元の中身は持たない（戻すのは、縮める前のバックアップから）。

## `senders` — 送り手 {#senders}

ページか file を置いた時の送り手 1 つが 1 行（pagetray 0.6.0 から）。置く時に、呼ぶ側が付随する id（`session_issuer`・`session_ref`）を書けば、置くたびに 1 行足す。置き場に castlist の URL（[動かす](https://uraitakahito.github.io/artifact-shelf/run.html) の表の「設定」）があれば、その時に castlist に聞いた答え（セッションの id・名・種類）も残す。

| 列 | 型 | 空 | 意味 |
|---|---|---|---|
| `id` | integer | 不可 | 行の番号。`pages.sender_id`・`files.sender_id` が指す |
| `session_issuer` | text | 不可 | 付随する id を出した物（`tpm` など） |
| `session_ref` | text | 不可 | 付随する id（`<種類>:<値>`。`claude.session:…` など） |
| `session_id` | text | 可 | castlist のセッションの id。castlist に聞かなかった（置き場に castlist の URL が無かった）時は空 |
| `session_name` | text | 可 | castlist のセッションの名（その時の物）。聞かなかった時は空 |
| `session_kind` | text | 可 | castlist のセッションの種類（`ai`・`human`）。聞かなかった時は空 |
| `resolved_at` | text | 可 | castlist が答えた時刻（答えの `as_of`）。聞かなかった時は空 |
| `created_at` | text | 不可 | 行を足した時刻 |

- 主キー: `(id)`
- 索引: `senders_session` `(session_id)`
- 書く所: `Db::put_page`・`Db::put_file`（ページ・file と同じ取引）。読む所: `Db::list`・`Db::list_files`・`Db::set_reply`（記録に添える）・`Db::facets`（絞り込みの候補）。
- **足すだけ**: trigger `senders_no_update`・`senders_no_delete` が、書き換えと消しを `append-only: senders` で断る。前からある表（`pages`・`files` など）には trigger を付けていない（返事の状態の書き換え・消すは前のまま）。
- **列の名（2.0.0）**: 1.x までの列の名は `actor_issuer`・`actor_ref`・`actor_id`・`actor_name`・`actor_kind`、索引は `senders_actor`。2.0.0 の移行 `0004_rename_session.sql` が、行の中身を替えずに `session_*` に替え、索引を `senders_session` に作り直した（trigger は列を名指さないので、そのまま。`pages.sender_id`・`files.sender_id` の外のキーも替わらない）。当てた後の DB は、1.x の image では開かない（1.x の server は、自分の知らない移行 4 を当てた DB を断る）。
- **聞けた・聞かなかった**: `session_id`・`session_name`・`session_kind`・`resolved_at` が空の行は、castlist に聞かなかった送り手（「未確認」）。castlist に聞けなかった時・castlist が知らない送り手の時は、ページも file も送り手の行も、何も残さない（[API の仕様](https://uraitakahito.github.io/artifact-shelf/api.html) の「送り手」）。
- `session_id` に外部キーは無い（セッションは castlist の DB にある）。

## `page_targets` — 見た物 {#page_targets}

ページが見た物（レビューのページ）・見てほしい物（レビューの依頼書）1 つが 1 行（pagetray 0.8.0 から）。依頼書 1 枚が頼みをいくつも持つので、1 枚に何行でもある。

| 列 | 型 | 空 | 意味 |
|---|---|---|---|
| `page_id` | integer | 不可 | 見たページ（`pages.id`） |
| `target` | text | 不可 | 見た物: この置き場のページの path（`/<project>/<key>/<kind>-<n>.html`）か、`https://` の URL（PR など） |

- 主キー: `(page_id, target)`
- 索引: `page_targets_target` `(target)`
- 書く所: `Db::add_marks`（足すだけ。同じ物は 1 つ）。読む所: `Db::list`（記録の `targets`。足した順）・`Db::reviews_of`（見られたページの側から、そのページを見たレビューを引く。`ListReviews`）。消す所: ページを消すと、外部キーの `on delete cascade` で一緒に消える。
- 見られたページを消しても、その path を見た物に持つ行は残る（その path の本文は `410` を返す）。消すのは TPM メンバーだけで数も少ないので、そのままにしている。

## ほかの表 {#others}

- `_sqlx_migrations`: sqlx が持つ表。当てた移行の番号と、その SQL の SHA-384 を覚えていて、起きる時に `crates/server/migrations/` の file と突き合わせる（合わなければ、移行を当てずに断る。後のバージョンが書いた DB など。[API の仕様](https://uraitakahito.github.io/artifact-shelf/api.html) の「データ」）。手で触らない。
- `pages_fts_` で始まる表: 上の「`pages_fts` — 全文の索引」のパネルの影の表。
