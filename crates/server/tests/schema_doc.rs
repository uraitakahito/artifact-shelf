//! 本の DB のページ（docs/figures/ の Archify の explainer。docs/src/db.md から開く）の元が、本物の DB の作りと合っているか。
//!
//! 一時の DB に `crates/server/migrations/` を当て、表・列・型・空を許すか・主キーと一意と索引と外部キーを SQLite から読み、
//! 日本語と英語の元（`db.ja.archify.md`・`db.en.archify.md`）と、表どうしの結びの図（`db-erd.ja.json`・`db-erd.en.json`）と比べる。
//! 元の、表ごとのパネルの形は次のとおり（ここが読む所。意味の文は読まない。英語は `no`・`yes`・`Primary key:`・`Unique:`・`Index:`）:
//!
//! ```text
//! ## `<表の名>` — <説明> {#<表の名>}
//! | `<列>` | <型（無ければ —）> | <不可 か 可> | <意味> |
//! - 主キー: `(<列>, …)`
//! - 一意: `(<列>, …)`
//! - 索引: `<索引の名>` `(<列>, …)`
//! ```
//!
//! 図（ERD の JSON）は、表（entities）・列の名と並びと型・主キー（`pk`）と一意（`uk`）と外部キー（`fk` と `references`）の印・
//! 結び（relationships）の両端の表を見る。用語集（docs/src/glossary.md）に表の名があるかも見る。

use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Row, SqlitePool};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::str::FromStr;

/// 表 1 つの作り。本物から読んだ物と、元から読んだ物を、同じ形にして比べる。
#[derive(Debug, Default, PartialEq)]
struct Table {
    /// 列の名・型（無ければ `—`）・空を許すか。列の順。
    columns: Vec<(String, String, bool)>,
    /// 主キーの列（無ければ空）。
    primary_key: Vec<String>,
    /// 一意の列の組。
    unique: BTreeSet<Vec<String>>,
    /// 索引の名と列。
    indexes: BTreeSet<(String, Vec<String>)>,
    /// 外部キー: 列と、指す先（`<表>.<列>`）。本物から読むだけ（図と比べる）。
    foreign_keys: BTreeSet<(String, String)>,
}

/// 元の言葉ごとの、file と、表ごとのパネルの決まった字。
struct Lang {
    page: &'static str,
    erd: &'static str,
    not_null: &'static str,
    nullable: &'static str,
    primary_key: &'static str,
    unique: &'static str,
    index: &'static str,
}

const LANGS: [Lang; 2] = [
    Lang {
        page: "docs/figures/db.ja.archify.md",
        erd: "docs/figures/db-erd.ja.json",
        not_null: "不可",
        nullable: "可",
        primary_key: "- 主キー: ",
        unique: "- 一意: ",
        index: "- 索引: ",
    },
    Lang {
        page: "docs/figures/db.en.archify.md",
        erd: "docs/figures/db-erd.en.json",
        not_null: "no",
        nullable: "yes",
        primary_key: "- Primary key: ",
        unique: "- Unique: ",
        index: "- Index: ",
    },
];

/// repo の頭（この crate は crates/server）からの path の file。
fn read(path: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

async fn migrated() -> SqlitePool {
    // 接続ごとに別の DB になるので、接続は 1 本だけ。
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(SqliteConnectOptions::from_str("sqlite::memory:").unwrap())
        .await
        .unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    pool
}

async fn index_columns(db: &SqlitePool, index: &str) -> Vec<String> {
    sqlx::query("select name from pragma_index_info(?1) order by seqno")
        .bind(index)
        .fetch_all(db)
        .await
        .unwrap()
        .iter()
        .map(|r| r.get("name"))
        .collect()
}

/// 本物の表。パネルに書く物（`tables`）と、名だけを書く物（sqlx の表・仮想の表の影の表。`others`）に分ける。
async fn actual(db: &SqlitePool) -> (BTreeMap<String, Table>, Vec<String>) {
    let rows = sqlx::query(
        "select name, sql from sqlite_schema where type = 'table' and name not like 'sqlite!_%' escape '!' order by name",
    )
    .fetch_all(db)
    .await
    .unwrap();
    let all: Vec<(String, String)> = rows.iter().map(|r| (r.get("name"), r.get("sql"))).collect();
    let virtuals: Vec<&str> = all
        .iter()
        .filter(|(_, sql)| sql.to_lowercase().starts_with("create virtual table"))
        .map(|(name, _)| name.as_str())
        .collect();
    let mut tables = BTreeMap::new();
    let mut others = Vec::new();
    for (name, _) in &all {
        let shadow = virtuals.iter().any(|v| name.starts_with(&format!("{v}_")));
        if shadow || name.starts_with("_sqlx_") {
            others.push(name.clone());
            continue;
        }
        let mut table = Table::default();
        let mut pk = Vec::new();
        for r in sqlx::query(
            r#"select name, type, "notnull", pk from pragma_table_info(?1) order by cid"#,
        )
        .bind(name)
        .fetch_all(db)
        .await
        .unwrap()
        {
            let column: String = r.get("name");
            let ty: String = r.get("type");
            let not_null: i64 = r.get("notnull");
            let pk_seq: i64 = r.get("pk");
            // strict の表では、主キーの列は空にならない。
            let nullable = not_null == 0 && pk_seq == 0;
            let ty = if ty.is_empty() {
                "—".to_owned()
            } else {
                ty.to_lowercase()
            };
            table.columns.push((column.clone(), ty, nullable));
            if pk_seq > 0 {
                pk.push((pk_seq, column));
            }
        }
        pk.sort();
        table.primary_key = pk.into_iter().map(|(_, c)| c).collect();
        for r in sqlx::query("select name, origin from pragma_index_list(?1)")
            .bind(name)
            .fetch_all(db)
            .await
            .unwrap()
        {
            let index: String = r.get("name");
            let origin: String = r.get("origin");
            let columns = index_columns(db, &index).await;
            match origin.as_str() {
                "u" => {
                    table.unique.insert(columns);
                }
                "c" => {
                    table.indexes.insert((index, columns));
                }
                _ => {} // pk: 主キーの列は pragma_table_info から取った
            }
        }
        for r in sqlx::query(r#"select "from", "table", "to" from pragma_foreign_key_list(?1)"#)
            .bind(name)
            .fetch_all(db)
            .await
            .unwrap()
        {
            let from: String = r.get("from");
            let to_table: String = r.get("table");
            let to: String = r.get("to");
            table
                .foreign_keys
                .insert((from, format!("{to_table}.{to}")));
        }
        tables.insert(name.clone(), table);
    }
    (tables, others)
}

/// `` `(a, b)` `` → `[a, b]`。
fn column_list(s: &str) -> Option<Vec<String>> {
    let inner = s.trim().strip_prefix("`(")?.strip_suffix(")`")?;
    Some(inner.split(',').map(|c| c.trim().to_owned()).collect())
}

/// 元の、表ごとのパネル。
fn documented(lang: &Lang, page: &str, errors: &mut Vec<String>) -> BTreeMap<String, Table> {
    let file = lang.page;
    let mut tables = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in page.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            current = heading
                .strip_prefix('`')
                .and_then(|h| h.split_once('`'))
                .map(|(name, _)| name.to_owned());
            if let Some(name) = &current
                && tables.insert(name.clone(), Table::default()).is_some()
            {
                errors.push(format!("{file} に表 {name} のパネルが 2 つある"));
            }
            continue;
        }
        let Some(table) = current.as_ref().and_then(|n| tables.get_mut(n)) else {
            continue;
        };
        let name = current.as_deref().unwrap();
        if let Some(row) = line.strip_prefix("| `") {
            let cells: Vec<&str> = row.split('|').map(str::trim).collect();
            let column = cells[0].trim_end_matches('`').to_owned();
            match (cells.get(1), cells.get(2)) {
                (Some(ty), Some(empty)) if *empty == lang.not_null || *empty == lang.nullable => {
                    table
                        .columns
                        .push((column, ty.to_lowercase(), *empty == lang.nullable))
                }
                (Some(_), Some(empty)) => errors.push(format!(
                    "{file} の {name} の列 {column} の空の欄が「{}」か「{}」でない: {empty}",
                    lang.not_null, lang.nullable
                )),
                _ => errors.push(format!(
                    "{file} の {name} の列 {column} の行に、型か空の欄が無い"
                )),
            }
        } else if let Some(rest) = line.strip_prefix(lang.primary_key) {
            match column_list(rest) {
                Some(c) => table.primary_key = c,
                None => errors.push(format!("{file} の {name} の主キーの行が読めない: {line}")),
            }
        } else if let Some(rest) = line.strip_prefix(lang.unique) {
            match column_list(rest) {
                Some(c) => {
                    table.unique.insert(c);
                }
                None => errors.push(format!("{file} の {name} の一意の行が読めない: {line}")),
            }
        } else if let Some(rest) = line.strip_prefix(lang.index) {
            let parsed = rest
                .strip_prefix('`')
                .and_then(|r| r.split_once("` "))
                .and_then(|(index, cols)| Some((index.to_owned(), column_list(cols)?)));
            match parsed {
                Some(i) => {
                    table.indexes.insert(i);
                }
                None => errors.push(format!("{file} の {name} の索引の行が読めない: {line}")),
            }
        }
    }
    tables
}

/// 表どうしの結びの図（ERD の JSON）が、本物の表と合っているか。
fn compare_erd(file: &str, erd: &str, want: &BTreeMap<String, Table>, errors: &mut Vec<String>) {
    let erd: serde_json::Value =
        serde_json::from_str(erd).unwrap_or_else(|e| panic!("{file}: {e}"));
    let mut drawn = BTreeSet::new();
    for entity in erd["entities"].as_array().into_iter().flatten() {
        let Some(name) = entity["id"].as_str() else {
            errors.push(format!("{file} に id の無い表がある"));
            continue;
        };
        drawn.insert(name.to_owned());
        let Some(table) = want.get(name) else {
            errors.push(format!("{file} の表 {name} は、本物の DB に無い"));
            continue;
        };
        let mut columns = Vec::new();
        let (mut pk, mut uk, mut fk) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
        for attribute in entity["attributes"].as_array().into_iter().flatten() {
            let column = attribute["name"].as_str().unwrap_or_default().to_owned();
            let ty = attribute["type"].as_str().unwrap_or("—").to_lowercase();
            // 印（key）は 1 つの字か、字の並び。
            let keys: Vec<&str> = match &attribute["key"] {
                serde_json::Value::String(k) => vec![k.as_str()],
                serde_json::Value::Array(ks) => ks.iter().filter_map(|k| k.as_str()).collect(),
                _ => Vec::new(),
            };
            for key in keys {
                match key {
                    "pk" => {
                        pk.insert(column.clone());
                    }
                    "uk" => {
                        uk.insert(column.clone());
                    }
                    "fk" => {
                        let to = attribute["references"].as_str().unwrap_or_default();
                        fk.insert((column.clone(), to.to_owned()));
                    }
                    _ => {}
                }
            }
            columns.push((column, ty));
        }
        let want_columns: Vec<(String, String)> = table
            .columns
            .iter()
            .map(|(c, ty, _)| (c.clone(), ty.clone()))
            .collect();
        if columns != want_columns {
            errors.push(format!(
                "{file} の {name} の列（名・並び・型）が違う: 本物は {want_columns:?}、図は {columns:?}"
            ));
        }
        let want_pk: BTreeSet<String> = table.primary_key.iter().cloned().collect();
        if pk != want_pk {
            errors.push(format!(
                "{file} の {name} の pk の印が違う: 本物は {want_pk:?}、図は {pk:?}"
            ));
        }
        let want_uk: BTreeSet<String> = table.unique.iter().flatten().cloned().collect();
        if uk != want_uk {
            errors.push(format!(
                "{file} の {name} の uk の印が違う: 本物は {want_uk:?}、図は {uk:?}"
            ));
        }
        if fk != table.foreign_keys {
            errors.push(format!(
                "{file} の {name} の fk の印が違う: 本物は {:?}、図は {fk:?}",
                table.foreign_keys
            ));
        }
    }
    let names: BTreeSet<String> = want.keys().cloned().collect();
    if drawn != names {
        errors.push(format!(
            "{file} の表が違う: 本物は {names:?}、図は {drawn:?}"
        ));
    }
    for relation in erd["relationships"].as_array().into_iter().flatten() {
        for end in ["from", "to"] {
            let table = relation[end].as_str().unwrap_or_default();
            if !names.contains(table) {
                errors.push(format!(
                    "{file} の結び {} の {end} の表 {table} は、本物の DB に無い",
                    relation["id"]
                ));
            }
        }
    }
    // 外部キーは、どれも結びの線に出す。
    for (from_table, table) in want {
        for (_, to) in &table.foreign_keys {
            let to_table = to.split_once('.').map_or(to.as_str(), |(t, _)| t);
            let drawn = erd["relationships"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|r| r["from"] == to_table && r["to"] == from_table.as_str());
            if !drawn {
                errors.push(format!(
                    "{file} に、外部キー {from_table} → {to_table} の結び（from {to_table}、to {from_table}）が無い"
                ));
            }
        }
    }
}

/// 空を許すかを、誤りの文に出す字。
fn allows(nullable: bool) -> &'static str {
    if nullable { "許す" } else { "許さない" }
}

fn compare(file: &str, name: &str, want: &Table, doc: &Table, errors: &mut Vec<String>) {
    let want_cols: Vec<&str> = want.columns.iter().map(|c| c.0.as_str()).collect();
    let doc_cols: Vec<&str> = doc.columns.iter().map(|c| c.0.as_str()).collect();
    for c in want_cols.iter().filter(|c| !doc_cols.contains(c)) {
        errors.push(format!("{name} の列 {c} が {file} に無い"));
    }
    for c in doc_cols.iter().filter(|c| !want_cols.contains(c)) {
        errors.push(format!("{file} の {name} の列 {c} は、本物の DB に無い"));
    }
    if want_cols.iter().all(|c| doc_cols.contains(c))
        && want_cols.len() == doc_cols.len()
        && want_cols != doc_cols
    {
        errors.push(format!(
            "{name} の列の並びが違う: 本物は {want_cols:?}、{file} は {doc_cols:?}"
        ));
    }
    for (w, d) in want
        .columns
        .iter()
        .zip(&doc.columns)
        .filter(|(w, d)| w.0 == d.0)
    {
        if w.1 != d.1 {
            errors.push(format!(
                "{name} の列 {} の型が違う: 本物は {}、{file} は {}",
                w.0, w.1, d.1
            ));
        }
        if w.2 != d.2 {
            errors.push(format!(
                "{name} の列 {} の空を許すかが違う: 本物は {}、{file} は {}",
                w.0,
                allows(w.2),
                allows(d.2)
            ));
        }
    }
    if want.primary_key != doc.primary_key {
        errors.push(format!(
            "{name} の主キーが違う: 本物は {:?}、{file} は {:?}",
            want.primary_key, doc.primary_key
        ));
    }
    if want.unique != doc.unique {
        errors.push(format!(
            "{name} の一意が違う: 本物は {:?}、{file} は {:?}",
            want.unique, doc.unique
        ));
    }
    if want.indexes != doc.indexes {
        errors.push(format!(
            "{name} の索引が違う: 本物は {:?}、{file} は {:?}",
            want.indexes, doc.indexes
        ));
    }
}

#[tokio::test]
async fn the_db_page_matches_the_migrated_schema() {
    let glossary = read("docs/src/glossary.md");
    let db = migrated().await;
    let (want, others) = actual(&db).await;
    let mut errors = Vec::new();

    for name in want.keys() {
        if !glossary.contains(&format!("`{name}`")) {
            errors.push(format!("表 {name} が用語集の code の名に無い"));
        }
    }
    for lang in &LANGS {
        let file = lang.page;
        let page = read(file);
        let doc = documented(lang, &page, &mut errors);
        for (name, table) in &want {
            match doc.get(name) {
                Some(d) => compare(file, name, table, d, &mut errors),
                None => errors.push(format!(
                    "表 {name} のパネルが {file} に無い（見出し ## `{name}` — … {{#{name}}}）"
                )),
            }
        }
        for name in doc.keys().filter(|n| !want.contains_key(*n)) {
            errors.push(format!("{file} の表 {name} は、本物の DB に無い"));
        }
        for name in &others {
            if !page.contains(&format!("`{name}`")) {
                errors.push(format!(
                    "表 {name} の名が {file} に無い（ほかの表のパネルか、仮想の表のパネルに書く）"
                ));
            }
        }
        compare_erd(lang.erd, &read(lang.erd), &want, &mut errors);
    }

    assert!(
        errors.is_empty(),
        "DB のページの元（docs/figures/）が本物の DB と合っていない（表を変えたら元も直し、ci/docs-figures.sh で描き直す）:\n- {}",
        errors.join("\n- ")
    );
}
