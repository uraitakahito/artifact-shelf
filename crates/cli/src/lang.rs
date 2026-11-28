//! CLI の言語（AI-48）。
//!
//! 置き場のサーバーは、言語を付けない頼みに英語の誤りの文を返す。CLI は、自分の言語を決めて、どの頼みにも
//! `Accept-Language` で付ける（CLI に出るサーバーの誤りの文が、CLI の言語と揃う）。
//!
//! 決め方: 環境変数 `PAGETRAY_LANG` → `LC_ALL` → `LC_MESSAGES` → `LANG` の順に見て、初めの空でない値で決める
//! （POSIX の決まり: 空でない `LC_ALL` は、後ろをみな上書きする）。`ja_JP.UTF-8`・`ja-JP` は `ja`。`C`・`POSIX`（`C.UTF-8` も）は
//! 「訳さない」の意味なので英語。どれも無い・`ja`・`en` のどちらでもなければ、既定の英語。GNU の `LANGUAGE` は見ない。
//! roster は、担当の席に `PAGETRAY_LANG=ja` を渡す（担当は日本語で読む）。

/// CLI の言語。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Ja,
}

/// 言語の環境が無い時の言語。
pub const DEFAULT: Lang = Lang::En;

impl Lang {
    /// サーバーへの頼みに付ける字（`Accept-Language` の値）。
    pub const fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ja => "ja",
        }
    }

    /// 言語の名（`ja`・`ja_JP.UTF-8`・`en-US` など）を、ja か en に寄せる。どちらでもなければ None。
    fn parse(value: &str) -> Option<Self> {
        let locale = value.split(['.', '@']).next().unwrap_or_default();
        let base = locale.split(['_', '-']).next().unwrap_or_default();
        if base.eq_ignore_ascii_case("ja") {
            Some(Lang::Ja)
        } else if base.eq_ignore_ascii_case("en") {
            Some(Lang::En)
        } else {
            None
        }
    }
}

/// 環境の言語。`var` は環境変数を読む関数。
pub fn from_env(var: impl Fn(&str) -> Option<String>) -> Lang {
    ["PAGETRAY_LANG", "LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|name| var(name))
        .find(|value| !value.is_empty())
        .and_then(|value| Lang::parse(&value))
        .unwrap_or(DEFAULT)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_owned())
        }
    }

    #[test]
    fn 言語の環境が無ければ英語() {
        assert_eq!(from_env(env(&[])), Lang::En);
        assert_eq!(
            from_env(env(&[("PAGETRAY_LANG", ""), ("LANG", "")])),
            Lang::En
        );
    }

    #[test]
    fn 初めの空でない値で決める() {
        assert_eq!(from_env(env(&[("LANG", "ja_JP.UTF-8")])), Lang::Ja);
        assert_eq!(from_env(env(&[("LANG", "en_US.UTF-8")])), Lang::En);
        // PAGETRAY_LANG がいちばん先。
        assert_eq!(
            from_env(env(&[("PAGETRAY_LANG", "ja"), ("LC_ALL", "en_US.UTF-8")])),
            Lang::Ja
        );
        assert_eq!(
            from_env(env(&[("PAGETRAY_LANG", "en"), ("LANG", "ja_JP.UTF-8")])),
            Lang::En
        );
        // 空でない LC_ALL は、LC_MESSAGES と LANG を上書きする。
        assert_eq!(
            from_env(env(&[("LC_ALL", "ja_JP.UTF-8"), ("LANG", "en_US.UTF-8")])),
            Lang::Ja
        );
        assert_eq!(
            from_env(env(&[
                ("LC_MESSAGES", "en_US.UTF-8"),
                ("LANG", "ja_JP.UTF-8")
            ])),
            Lang::En
        );
        // 空の値は、無い物として次を見る。
        assert_eq!(
            from_env(env(&[
                ("PAGETRAY_LANG", ""),
                ("LC_ALL", ""),
                ("LANG", "ja-JP")
            ])),
            Lang::Ja
        );
    }

    #[test]
    fn c_と_posix_と_ほかの言語は英語() {
        assert_eq!(
            from_env(env(&[("LC_ALL", "C"), ("LANG", "ja_JP.UTF-8")])),
            Lang::En
        );
        assert_eq!(from_env(env(&[("LANG", "C.UTF-8")])), Lang::En);
        assert_eq!(from_env(env(&[("LANG", "POSIX")])), Lang::En);
        assert_eq!(from_env(env(&[("PAGETRAY_LANG", "fr")])), Lang::En);
    }
}
