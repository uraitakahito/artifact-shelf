//! CLI が出す字を、訳の file から引く（AI-48。サーバーの crates/server/src/i18n.rs と同じ形）。
//!
//! - 文は、言語ごとの file（`crates/cli/locales/{en,ja}/main.ftl`。Fluent）に置き、コードは鍵で引く。
//!   file は build の時に binary へ埋める（CLI の包みに入るのは binary だけ）。
//! - 言語は、起こす時に 1 度決めて（[`crate::lang::decide`]）、[`choose`] で覚える。CLI は 1 回で終わる process なので、
//!   後から替わらない。決める前に引けば、既定の英語（[`DEFAULT`]）。
//! - 鍵の節は 2 つ:
//!   - help の字（`help-…`・`value-…`・`choice-…`）: 鍵は、命令の木から機械で作る（[`crate::help`]）。コードに鍵の字は書かない。
//!   - 出力の字（stdout・stderr に出す文）: 鍵を字でじかに書いて [`text`]・[`text_with`] で引く
//!     （試験が、コードの中の鍵と訳の file を突き合わせる）。今はまだ無い（コードに日本語のまま）。
#![allow(dead_code)] // 形だけ（試験を先に書く段）。訳の file はまだ引かず、どの鍵にも鍵の字を返す。
use std::fmt::Display;
use std::sync::OnceLock;

use crate::lang::{DEFAULT, Lang};

/// 起こす時に決めた言語。
static CHOSEN: OnceLock<Lang> = OnceLock::new();

/// この process の言語を決める（起こす時に 1 度だけ。2 度目からは何もしない）。
pub fn choose(lang: Lang) {
    let _ = CHOSEN.set(lang);
}

/// この process の言語。[`choose`] の前は [`DEFAULT`]。
pub fn chosen() -> Lang {
    CHOSEN.get().copied().unwrap_or(DEFAULT)
}

/// 鍵の文を、決めた言語で返す。
pub fn text(key: &str) -> String {
    text_with(key, &[])
}

/// 鍵の文に値を入れて、決めた言語で返す。値は字にして入れる（数も字のまま。言語ごとの桁の区切りを付けない）。
pub fn text_with(key: &str, values: &[(&'static str, &dyn Display)]) -> String {
    text_in(chosen(), key, values)
}

/// 鍵の文に値を入れて、名指した言語で返す。鍵が無ければ、鍵の字（試験が、無い鍵を止める）。
pub fn text_in(_lang: Lang, key: &str, _values: &[(&'static str, &dyn Display)]) -> String {
    key.to_owned()
}

/// 鍵が訳の file に在る時だけ、その文を名指した言語で返す（在れば差し替える、の形の鍵のため）。
#[allow(dead_code)]
pub fn find_in(_lang: Lang, _key: &str) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 名指した言語で引き_決める前は英語() {
        assert_eq!(text_in(Lang::Ja, "help-status-json", &[]), "JSON で出す");
        assert_eq!(text_in(Lang::En, "help-status-json", &[]), "Print as JSON");
        // 試験の process は言語を決めない。
        assert_eq!(chosen(), Lang::En);
        assert_eq!(text("help-status-json"), "Print as JSON");
    }

    #[test]
    fn 無い鍵は_鍵の字を返す() {
        assert_eq!(text_in(Lang::Ja, "no-such-key", &[]), "no-such-key");
        assert_eq!(find_in(Lang::Ja, "no-such-key"), None);
        assert_eq!(find_in(Lang::Ja, "value-kind").as_deref(), Some("種類"));
    }
}
