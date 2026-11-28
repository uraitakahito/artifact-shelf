//! 頁の印（nextToken）: 中身の字を改行で繋ぎ、16 進にした物。中は読まずに、前の答えの物をそのまま渡してもらう。
//! 頭の字は検索の種類で、ほかの検索の印と分ける（castlist の server の crates/server/src/token.rs と同じ形）。

use crate::i18n::text;

/// 崩れた印の訳。
pub fn broken() -> String {
    text("token-broken")
}

/// 印を使う検索（ほかの検索の印を渡された時の文を、検索ごとに引く。言語で語順が違うので、文を分ける）。
#[derive(Clone, Copy)]
pub enum Search {
    Pages,
    Files,
    Messages,
}

impl Search {
    /// ほかの検索の印の訳（今の検索が self）。
    fn other(self) -> String {
        match self {
            Search::Pages => text("token-other-pages"),
            Search::Files => text("token-other-files"),
            Search::Messages => text("token-other-messages"),
        }
    }
}

/// 字を改行で繋ぎ、16 進にする。
pub fn encode(parts: &[&str]) -> String {
    parts
        .join("\n")
        .bytes()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// 16 進を戻し、改行で分ける。崩れていれば（空の物も）None。
pub fn decode(token: &str) -> Option<Vec<String>> {
    if token.is_empty()
        || !token.len().is_multiple_of(2)
        || !token.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return None;
    }
    let bytes = (0..token.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&token[i..i + 2], 16))
        .collect::<Result<Vec<u8>, _>>()
        .ok()?;
    let text = String::from_utf8(bytes).ok()?;
    Some(text.split('\n').map(str::to_owned).collect())
}

/// 印を戻し、`kind` の検索の `n` 個の中身（頭の種類を含む）を返す。崩れた物と、種類が同じで数の違う物は崩れた印、
/// 種類の違う物はほかの検索の印（`search` は今の検索）の訳。
pub fn read(token: &str, kind: &str, n: usize, search: Search) -> Result<Vec<String>, String> {
    let parts = decode(token).ok_or_else(broken)?;
    if parts[0] != kind {
        return Err(search.other());
    }
    if parts.len() != n {
        return Err(broken());
    }
    Ok(parts)
}

/// 一覧（ページと file）の並べ方の名（定義の `PageSort` の字）。
pub fn sort_name(oldest: bool) -> &'static str {
    if oldest { "createdAt" } else { "-createdAt" }
}

/// 一覧の次の頁の印: 検索の種類・並べ方・前の頁の最後の行の、置いた時刻（残す字）と id。
pub fn next(kind: &str, oldest: bool, created_at: &str, id: i64) -> String {
    next_by(kind, sort_name(oldest), created_at, id)
}

/// 一覧の頁の印を読む（前の頁の最後の行の、置いた時刻と id）。崩れた物・ほかの検索の物・sort の違う物は、その訳。
/// ほかの条件は印に結ばない（castlist の ListActors と同じ）。
pub fn after(
    token: &str,
    kind: &str,
    search: Search,
    oldest: bool,
) -> Result<(String, i64), String> {
    after_by(token, kind, search, sort_name(oldest))
}

/// 並べ方の名（`sort`）を名指す [`next`]（置いた時刻のほかの時刻で並べる一覧。メッセージは送った時刻）。
pub fn next_by(kind: &str, sort: &str, at: &str, id: i64) -> String {
    encode(&[kind, sort, at, &id.to_string()])
}

/// 並べ方の名（`sort`）を名指す [`after`]。
pub fn after_by(
    token: &str,
    kind: &str,
    search: Search,
    sort: &str,
) -> Result<(String, i64), String> {
    let parts = read(token, kind, 4, search)?;
    let [_, token_sort, at, id] = &parts[..] else {
        return Err(broken());
    };
    if token_sort != sort {
        return Err(text("token-other-sort"));
    }
    let id = id.parse().map_err(|_| broken())?;
    Ok((at.clone(), id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Lang, in_lang};

    const BROKEN: &str = "nextToken が読めない（前の答えの nextToken を、そのまま渡す）";

    #[test]
    fn a_token_reads_back_and_a_broken_or_other_one_is_refused() {
        in_lang(Lang::Ja, || {
            let token = encode(&["pages", "-createdAt", "2026-11-24T00:00:00.000Z", "7"]);
            assert_eq!(
                read(&token, "pages", 4, Search::Pages),
                Ok(vec![
                    "pages".to_owned(),
                    "-createdAt".to_owned(),
                    "2026-11-24T00:00:00.000Z".to_owned(),
                    "7".to_owned()
                ])
            );
            assert_eq!(
                read(&token, "files", 4, Search::Files),
                Err("nextToken が読めない（file の検索の nextToken ではない）".to_owned())
            );
            assert_eq!(
                read(&token, "messages", 4, Search::Messages),
                Err("nextToken が読めない（メッセージの検索の nextToken ではない）".to_owned())
            );
            assert_eq!(
                read(&encode(&["files", "x"]), "pages", 4, Search::Pages),
                Err("nextToken が読めない（ページの検索の nextToken ではない）".to_owned())
            );
            // 種類が同じで、中身の数が違う物は崩れた印。
            for broken in [
                "zz",
                "abc",
                "ff",
                "",
                &encode(&["pages", "x"]),
                &encode(&["pages"]),
            ] {
                assert_eq!(
                    read(broken, "pages", 4, Search::Pages),
                    Err(BROKEN.to_owned()),
                    "{broken}"
                );
            }
        });
    }

    #[test]
    fn 言語を決めない所では_英語の文() {
        assert_eq!(
            read("ff", "pages", 4, Search::Pages),
            Err(
                "Cannot read nextToken (pass the nextToken from the previous answer unchanged)"
                    .to_owned()
            )
        );
    }
}
