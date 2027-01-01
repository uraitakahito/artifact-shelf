# DB schema {#db}

The store keeps pages and files in a single SQLite file (where it lives is in the "DB" row of the table in [Running](https://uraitakahito.github.io/artifact-shelf/en/run.html)). This page describes its tables, columns, unique constraints and indexes, and how the tables relate. Intended readers: people who change the migration SQL, and people who examine a DB [backup](https://uraitakahito.github.io/artifact-shelf/en/run.html#back-up-the-db) with `sqlite3`.

- **The SQL in `crates/server/migrations/` creates the tables**: On startup, the server applies those not yet applied. Applied SQL is never edited; add a file with the next number instead ("Never change an applied migration" in [Development](https://uraitakahito.github.io/artifact-shelf/en/development.html)). [](source:migrations)
- **A test compares this page with the real DB**: `crates/server/tests/schema_doc.rs` compares the tables, columns, types, nullability, primary keys, unique constraints, and indexes of the migrated DB with the sources of this page (`docs/figures/db.ja.archify.md` and the English `db.en.archify.md`, and the ERDs `db-erd.ja.json` and `db-erd.en.json`). When you change a table or a column, update the sources in the same PR and redraw the page. The test reads them, so keep the shape of each table's panel (the heading, the column table, and the primary key, unique, and index lines). [](source:schema-doc)
- Every table is `strict` (a value that does not match the column type is rejected). All times are UTC ISO strings (`2026-11-21T12:34:56.789Z`).

@meta locale=en feedback_links=false
@answer scope="The artifact-shelf DB (SQLite) after the SQL in `crates/server/migrations/` is applied. The book's contents are at https://uraitakahito.github.io/artifact-shelf/en/"
@source migrations title="crates/server/migrations/ (the SQL that creates the tables)" url=https://github.com/uraitakahito/artifact-shelf/tree/main/crates/server/migrations
@source schema-doc title="crates/server/tests/schema_doc.rs (the test that compares this page with the real DB)" url=https://github.com/uraitakahito/artifact-shelf/blob/main/crates/server/tests/schema_doc.rs
@source db-rs title="crates/server/src/db.rs (connections, migrations, SQL)" url=https://github.com/uraitakahito/artifact-shelf/blob/main/crates/server/src/db.rs

## How the tables relate {#relations}

@diagram erd id=db-erd source=db-erd.en.json title="artifact-shelf tables"

@steps id=tables-walk
| step-pages | pages | One row per stored page. Its columns are in the "pages — pages" panel. | db-erd | pages |
| step-pages-fts | pages_fts | The full-text index of pages. Its `rowid` is `pages.id`. | db-erd | pages_fts |
| step-removed | removed | Numbers of removed pages, kept so that their URLs return `410`. | db-erd | removed |
| step-files | files | One row per file referenced from pages. | db-erd | files |
| step-files-removed | files_removed | Numbers of removed files. | db-erd | files_removed |
| step-file-shrinks | file_shrinks | Original values of files the store shrank, and reasons for not shrinking. Removed with the file. | db-erd | file_shrinks |
| step-senders | senders | Senders. An append-only table. | db-erd | senders |
| step-page-targets | page_targets | What review pages looked at. Deleted together with the page. | db-erd | page_targets |

Figure: solid lines are joins through a foreign key or `rowid`; dashed lines are tables that only share values (project, Key, and so on). Select a table to see its columns and relations; you can also trace relations, search by name, zoom, and switch between light and dark themes.

**There are only four foreign keys**: `pages.sender_id` and `files.sender_id` reference `senders.id` (`on delete restrict on update restrict`; since pagetray 0.6.0). `page_targets.page_id` references `pages.id` (`on delete cascade on update restrict`: deleting a page deletes its target rows too; since pagetray 0.8.0). `file_shrinks.file_id` references `files.id` (`on delete cascade on update restrict`: deleting a file deletes its shrink row too; since 2.3.0). Other tables relate only by sharing values (project, Key, and so on), and the SQL in `crates/server/src/db.rs` keeps them consistent. [](source:db-rs)
- **Per-connection settings**: `Db::open` sets `PRAGMA foreign_keys = ON` and `PRAGMA recursive_triggers = ON` on both the reading and the writing connections (in SQLite, both take effect per connection). After applying the migrations it runs `PRAGMA foreign_key_check`, and if even one row fails the check, the server does not start.
- **Senders**: when a page or a file is put and the caller writes an attached id, one row is added to `senders` and that row points to it (in the same transaction). `senders` is an append-only table; triggers reject both updates and deletes. Deleting a page or a file leaves its sender row.
- **Numbers**: A page's number is the largest number for the same project, Key, and kind across both `pages` and `removed`, plus 1. Files work the same way, using `files` and `files_removed`. So a removed number is never used again. There is only one writing connection, so taking numbers happens one at a time.
- **Delete**: In a single transaction, copies the number into `removed` (`files_removed` for files) and deletes the rows in `pages_fts` and `pages` (`files` for files). The body is not kept.
- **Pages and files**: A page body refers to a file only by its path (`files/<word>-<n>.<extension>`); the DB does not link them. Deleting one leaves the other.
- **There is no message record table**: the table `messages` that pagetray 1.1.0 to 2.1.1 had (migration 0002) is dropped by migration 0003 (its rows go with it; message records stay in pagetray). The `senders` rows the records pointed to remain.

## `pages` — pages {#pages}

One row per stored page. Putting it again makes a different row with a different number. After a page is put, only the three reply-state columns (`asked_at`, `answered_at`, `waits_on`) and the review verdict (`verdict`) are ever rewritten.

| Column | Type | Null | Meaning |
|---|---|---|---|
| `id` | integer | no | Row number. Same as `rowid` in `pages_fts` |
| `project` | text | no | Project name (the first level of the URL) |
| `key` | text | no | Key (the second level of the URL) |
| `kind` | text | no | Kind name |
| `n` | integer | no | Number (from 1 per project, Key, and kind) |
| `title` | text | no | Title taken from the body's `<title>` |
| `role` | text | no | Role of whoever put it (`unknown` if not known) |
| `workspace` | text | no | Workspace ID of whoever put it (an empty string if not known) |
| `created_at` | text | no | Time it was put |
| `body` | blob | no | The body: the HTML exactly as put |
| `asked_at` | text | yes | When the page was marked as waiting for a reply. Null if no reply was asked for (since pagetray 0.5.0) |
| `answered_at` | text | yes | When it was answered. Null if not answered yet (since pagetray 0.5.0) |
| `sender_id` | integer | yes | Sender (`senders.id`). Null for pages put without an attached id and for pages put before pagetray 0.6.0 |
| `waits_on` | text | yes | Whose reply the page is waiting for (`review` or `tpm`). Null means the HUMAN (since pagetray 0.8.0; null on pages that existed before) |
| `verdict` | text | yes | The review verdict (`approve`, `concerns`, `reject`, `not-assessed`). Null if not written (since pagetray 0.8.0) |

- Primary key: `(id)`
- Unique: `(project, key, kind, n)`
- Index: `pages_created` `(created_at)`
- Index: `pages_waiting` `(asked_at)`
- Index: `pages_sender` `(sender_id)`
- `pages_waiting` is an index over only the rows waiting for a reply (`asked_at` set, `answered_at` null).
- Written by `Db::put_page`, `Db::set_reply` (the reply state only), and `Db::add_marks` (the verdict only). Read by `Db::body`, `Db::list`, `Db::facets`. Deleted by `Db::remove`.
- **Reply state**: with both `asked_at` and `answered_at` null, no reply was asked for. With `asked_at` set and `answered_at` null, the page is waiting for a reply. With `answered_at` set, it has been answered. Pages put before pagetray 0.5.0 have both null. Whose reply it is comes from `waits_on`; the counts and filters for "Waiting for reply" and "Answered" (`reply` without `on`) look only at rows whose `waits_on` is null (the HUMAN).
- `waits_on` and `verdict` accept only the names above, through an SQL `check`.

## `pages_fts` — full-text index {#pages_fts}

The [full-text index](https://uraitakahito.github.io/artifact-shelf/en/glossary.html) (an SQLite FTS5 virtual table). `tokenize='trigram'` splits text into 3-character pieces, so Japanese words can be looked up too. One row per page, and `rowid` is `pages.id`.

| Column | Type | Null | Meaning |
|---|---|---|---|
| `title` | — | yes | Copy of `pages.title` |
| `text` | — | yes | Body text with tags, scripts, and styles removed (`crates/server/src/text.rs`). The body itself is not kept here |

- Written by `Db::put_page` (in the same transaction as `pages`). Read by `Db::list` (uses the index when every search word has 3 or more characters, and scans when a word is shorter). Deleted by `Db::remove`.
- FTS5 creates shadow tables that hold the contents (`pages_fts_data`, `pages_fts_idx`, `pages_fts_content`, `pages_fts_docsize`, `pages_fts_config`). Do not touch them by hand.

## `removed` — numbers of removed pages {#removed}

One row per removed page, without the body. Kept so that no number is used twice (an old URL never points to a different page) and so that a removed page's URL returns `410`.

| Column | Type | Null | Meaning |
|---|---|---|---|
| `project` | text | no | Project of the removed page |
| `key` | text | no | Key of the removed page |
| `kind` | text | no | Kind of the removed page |
| `n` | integer | no | Number of the removed page |
| `removed_at` | text | no | Time it was removed |

- Primary key: `(project, key, kind, n)`
- Written by `Db::remove`. Read by `Db::put_page` (when choosing a number, and when refusing a number named in an import) and `Db::removed_at` (when returning `410`).

## `files` — files {#files}

One row per file (an image, a PDF, or a text file) referenced from pages. Putting it again makes a different row with a different number.

| Column | Type | Null | Meaning |
|---|---|---|---|
| `id` | integer | no | Row number |
| `project` | text | no | Project name (the first level of the URL) |
| `key` | text | no | Key (the second level of the URL) |
| `name` | text | no | Name word (the part without the extension and number) |
| `ext` | text | no | Extension (the accepted list is in `crates/api`) |
| `n` | integer | no | Number (from 1 per project, Key, name, and extension) |
| `type` | text | no | `Content-Type` used when serving it (decided by the extension) |
| `size` | integer | no | Number of bytes |
| `sha256` | text | no | SHA-256 of the contents (lowercase hex) |
| `role` | text | no | Role of whoever put it (`unknown` if not known) |
| `workspace` | text | no | Workspace ID of whoever put it (an empty string if not known) |
| `created_at` | text | no | Time it was put |
| `body` | blob | no | The contents exactly as put |
| `sender_id` | integer | yes | Sender (`senders.id`). Null for files put without an attached id, files uploaded from pagetray's screens before its 2.0.0, and files put before pagetray 0.6.0 |

- Primary key: `(id)`
- Unique: `(project, key, name, ext, n)`
- Index: `files_created` `(created_at)`
- Index: `files_sender` `(sender_id)`
- Index: `files_shrinkable` `(created_at, size)`
- Written by `Db::put_file`, `Db::swap_shrunk` (swaps in the shrunk contents) and `Db::unshrink_from` (writes back). Read by `Db::file_body`, `Db::list_files`, `Db::shrink_pending`, `Db::shrink_candidates`, `Db::shrink_body`. Deleted by `Db::remove_files`.
- **Shrinking (since 2.3.0)**: the store shrinks png and jpg files that have been there for some days into WebP, and replaces `body`, `size`, `sha256` and `type` with the shrunk ones (the name and number stay; the original values go to `file_shrinks`). The index `files_shrinkable` covers only the rows with `ext in ('png', 'jpg', 'jpeg')`, so the count and total size of the shrink candidates are read without reading `body`.

## `files_removed` — numbers of removed files {#files_removed}

One row per removed file, without the contents. Kept for the same reasons as `removed`.

| Column | Type | Null | Meaning |
|---|---|---|---|
| `project` | text | no | Project of the removed file |
| `key` | text | no | Key of the removed file |
| `name` | text | no | Name word of the removed file |
| `ext` | text | no | Extension of the removed file |
| `n` | integer | no | Number of the removed file |
| `removed_at` | text | no | Time it was removed |

- Primary key: `(project, key, name, ext, n)`
- Written by `Db::remove_files`. Read by `Db::put_file` and `Db::file_removed_at`.

## `file_shrinks` — shrink records {#file_shrinks}

One row per file the store shrank, or will never shrink (since 2.3.0; migration 0005). It is a separate table rather than new columns in `files`, because added columns would sit after `body` (a large blob), and every list would read through `body`.

| Column | Type | Null | Meaning |
|---|---|---|---|
| `file_id` | integer | no | The shrunk or skipped file (`files.id`) |
| `shrunk_at` | text | yes | Time it was shrunk. Null for skipped rows |
| `original_size` | integer | yes | Bytes before shrinking (null when an import did not know) |
| `original_sha256` | text | yes | SHA-256 before shrinking (same) |
| `original_type` | text | yes | `Content-Type` before shrinking (same) |
| `skip` | text | yes | Why it is never shrunk (`large`, `animated`, `bigger`, `failed`, `restored`). Null for shrunk rows |

- Primary key: `(file_id)`
- Written by `Db::swap_shrunk` (when shrunk; in the same transaction as the swap in `files`), `Db::skip_shrink`, `Db::put_file` (when imported as shrunk) and `Db::unshrink_from` (when written back; sets `restored`). Read by `Db::list_files`, `Db::file_body`, `Db::shrink_totals`. Deleted with the file through the foreign key's `on delete cascade`.
- Exactly one of `shrunk_at` and `skip` is set (a check). The original contents are not kept (they come back from a backup taken before shrinking).

## `senders` — senders {#senders}

One row per sender of a put page or file (since pagetray 0.6.0). When the caller writes an attached id (`session_issuer`, `session_ref`) at put time, one row is added for each put. If the store has a castlist URL ("Settings" in the table in [Running](https://uraitakahito.github.io/artifact-shelf/en/run.html)), the answer castlist gave at that time (the session's id, name, and kind) is recorded too.

| Column | Type | Null | Meaning |
|---|---|---|---|
| `id` | integer | no | Row number. Referenced by `pages.sender_id` and `files.sender_id` |
| `session_issuer` | text | no | What issued the attached id (such as `tpm`) |
| `session_ref` | text | no | The attached id (`<type>:<value>`, such as `claude.session:…`) |
| `session_id` | text | yes | The castlist session's id. Null when castlist was not asked (the store had no castlist URL) |
| `session_name` | text | yes | The castlist session's name (as of that time). Null when castlist was not asked |
| `session_kind` | text | yes | The castlist session's kind (`ai`, `human`). Null when castlist was not asked |
| `resolved_at` | text | yes | When castlist answered (`as_of` in the answer). Null when castlist was not asked |
| `created_at` | text | no | Time the row was added |

- Primary key: `(id)`
- Index: `senders_session` `(session_id)`
- Written by `Db::put_page` and `Db::put_file` (in the same transaction as the page or file). Read by `Db::list`, `Db::list_files`, `Db::set_reply` (added to the record), `Db::facets` (filter choices).
- **Append-only**: the triggers `senders_no_update` and `senders_no_delete` reject updates and deletes with `append-only: senders`. The existing tables (`pages`, `files`, and so on) have no triggers (rewriting the reply state and deleting work as before).
- **Column names (2.0.0)**: up to 1.x the columns were `actor_issuer`, `actor_ref`, `actor_id`, `actor_name`, and `actor_kind`, and the index was `senders_actor`. The 2.0.0 migration `0004_rename_session.sql` renamed them to `session_*` without changing the row contents, and rebuilt the index as `senders_session` (the triggers do not name columns, so they stay as they are; the foreign keys `pages.sender_id` and `files.sender_id` do not change either). A migrated DB cannot be opened by a 1.x image (a 1.x server refuses a DB with migration 4, which it does not know).
- **Asked or not asked**: a row whose `session_id`, `session_name`, `session_kind`, and `resolved_at` are null is a sender for which castlist was not asked ("unconfirmed"). When castlist could not be asked, or castlist does not know the sender, nothing is kept: no page, no file, and no sender row ("Senders" in the [API specification](https://uraitakahito.github.io/artifact-shelf/en/api.html)).
- `session_id` has no foreign key (sessions live in castlist's DB).

## `page_targets` — targets {#page_targets}

One row per target of a page: something a review page looked at, or something a review brief asks to be looked at (since pagetray 0.8.0). One brief can carry several requests, so a page can have any number of rows.

| Column | Type | Null | Meaning |
|---|---|---|---|
| `page_id` | integer | no | The page that has the target (`pages.id`) |
| `target` | text | no | The target: a path of a page in this store (`/<project>/<key>/<kind>-<n>.html`) or an `https://` URL (such as a PR) |

- Primary key: `(page_id, target)`
- Index: `page_targets_target` `(target)`
- Written by `Db::add_marks` (only added; duplicates are kept once). Read by `Db::list` (the `targets` of the record, in the order added) and `Db::reviews_of` (from the side of the reviewed page, finds the reviews that looked at it; `ListReviews`). Deleted together with the page, through the foreign key's `on delete cascade`.
- Deleting a reviewed page leaves the rows that hold its path as a target (the body at that path then returns `410`). Only the TPM deletes pages and rarely, so this is left as is.

## Other tables {#others}

- `_sqlx_migrations`: A table owned by sqlx. It records the numbers of applied migrations and the SHA-384 of their SQL, and checks them against the files in `crates/server/migrations/` on startup (on a mismatch, it refuses without applying migrations: a database written by a later version, for example; "Data" in the [API specification](https://uraitakahito.github.io/artifact-shelf/en/api.html)). Do not touch it by hand.
- Tables starting with `pages_fts_`: the shadow tables of `pages_fts` (the "`pages_fts` — full-text index" panel above).