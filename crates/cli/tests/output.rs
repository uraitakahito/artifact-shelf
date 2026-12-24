//! 出力の字の言語（AI-48）: stdout・stderr に出す文が、決めた言語で出る。同じ commit の server に向けて打つ。
//! - 英語（`ARTIFACT_SHELF_LANG=en`）: 置く・一覧・消す前の確かめ・無いページ・使い方の誤り・status・応えない置き場。
//!   かなと漢字が無い（値として埋まる字を除く）。
//! - 日本語: 行をまたぐ出力（status・消す前の確かめ）の行の並びが、鍵へ移す前と同じ（1 行ごとの字は、src/i18n.rs の写しの表が見る）。
#![allow(clippy::disallowed_methods)]

mod common;

use common::{PNG, Ran, Server, canned, closed_url, html, run_with};

const EN: &[(&str, &str)] = &[("ARTIFACT_SHELF_LANG", "en")];
const TPM: &str = "role=tpm&workspace=workspace:1";

fn en(url: &str, args: &[&str]) -> Ran {
    run_with(url, args, EN, None)
}

/// かなと漢字（と、全角の記号）が無い。
#[track_caller]
fn no_japanese(text: &str) {
    let found = text.lines().find(|line| {
        line.chars().any(|c| {
            matches!(c, '\u{3040}'..='\u{30ff}' | '\u{4e00}'..='\u{9fff}' | '\u{ff00}'..='\u{ffef}' | '\u{3000}'..='\u{303f}')
        })
    });
    assert_eq!(found, None);
}

#[test]
fn 英語で_置いた時は_url_だけ_見ていない画像は英語で断る() {
    let s = Server::start();
    let ran = run_with(
        &s.url,
        &[
            "page", "put", "-", "-p", "p", "-k", "AI-22", "--kind", "plan",
        ],
        EN,
        Some(html("Plan", "one").as_bytes()),
    );
    assert_eq!(ran.code, 0, "{}", ran.stderr);
    assert_eq!(ran.stdout, format!("{}/p/AI-22/plan-1.html\n", s.url));
    assert_eq!(ran.stderr, "");

    let file = std::env::temp_dir().join(format!(
        "artifact-shelf-output-en-{}.png",
        std::process::id()
    ));
    std::fs::write(&file, PNG).unwrap();
    let shown = file.to_str().unwrap();
    let ran = en(&s.url, &["file", "put", shown, "-p", "p", "-k", "AI-22"]);
    std::fs::remove_file(&file).unwrap();
    assert_eq!(ran.code, 1, "{}", ran.stderr);
    assert_eq!(
        ran.stderr,
        format!(
            "artifact-shelf: A person must look at images and PDFs before they are put (nothing was sent). Open the file (with the Read tool if you are an agent), check that no tokens, keys, personal information, other people's screens, or paths of this Mac (such as the name of the home folder) show in it, and run again with --reviewed: {shown}\n"
        )
    );
}

#[test]
fn 英語で_一覧の続きの知らせと_知らない欄の誤り() {
    let s = Server::start();
    s.place("p", "AI-22", "plan", TPM, &html("Plan", "one"));
    s.place("p", "AI-22", "plan", TPM, &html("Plan", "two"));
    let ran = en(&s.url, &["page", "list", "-p", "p", "-L", "1"]);
    assert_eq!(ran.code, 0, "{}", ran.stderr);
    assert_eq!(ran.stdout.lines().count(), 1, "{}", ran.stdout);
    let token = ran
        .stderr
        .split("--next-token ")
        .nth(1)
        .map(|rest| {
            rest.chars()
                .take_while(char::is_ascii_alphanumeric)
                .collect::<String>()
        })
        .unwrap_or_else(|| panic!("{}", ran.stderr));
    assert_eq!(
        ran.stderr,
        format!(
            "artifact-shelf: There are more (for the next batch, run the same command with --next-token {token})\n"
        )
    );
    no_japanese(&ran.stdout);

    let ran = en(&s.url, &["page", "list", "--json=nope"]);
    assert_eq!(ran.code, 2);
    assert!(
        ran.stderr
            .starts_with("artifact-shelf: No such field for --json: nope (available: "),
        "{}",
        ran.stderr
    );
    no_japanese(&ran.stderr);
}

#[test]
fn 英語で_消す前の確かめと_消した後() {
    let s = Server::start();
    let page = s.place("p", "AI-22", "plan", TPM, &html("Plan", "one"));
    let url = format!("{}{page}", s.url);
    let ran = en(&s.url, &["page", "delete", &url]);
    assert_eq!(ran.code, 0, "{}", ran.stderr);
    assert_eq!(
        ran.stdout,
        format!(
            "Pages to delete (1; cannot be undone; nothing deleted yet):\n{url}\tPlan\nTo delete, add --yes to the same command\n"
        )
    );
    let ran = en(&s.url, &["page", "delete", &url, "--yes"]);
    assert_eq!(ran.stdout, format!("Deleted pages (1):\n{url}\n"));
    let ran = en(&s.url, &["page", "delete", &url, "--yes"]);
    assert_eq!(ran.stdout, "No pages to delete in the page store\n");

    let file = s.place_file(
        "p",
        "AI-22",
        &format!("name=shot.png&{TPM}"),
        "image/png",
        PNG,
    );
    let url = format!("{}{file}", s.url);
    let ran = en(&s.url, &["file", "delete", &url]);
    assert_eq!(ran.code, 0, "{}", ran.stderr);
    assert_eq!(
        ran.stdout,
        format!(
            "Files to delete (1; cannot be undone; nothing deleted yet):\n{url}\t{} bytes\nTo delete, add --yes to the same command\n",
            PNG.len()
        )
    );
    let ran = en(&s.url, &["file", "delete", &url, "--yes"]);
    assert_eq!(ran.stdout, format!("Deleted files (1):\n{url}\n"));

    // 消さない印（ARTIFACT_SHELF_NO_DELETE）の断りも英語。
    let ran = run_with(
        &s.url,
        &["page", "delete", "-p", "p", "--yes"],
        &[
            ("ARTIFACT_SHELF_LANG", "en"),
            ("ARTIFACT_SHELF_NO_DELETE", "1"),
        ],
        None,
    );
    assert_eq!(ran.code, 1);
    assert_eq!(
        ran.stderr,
        "artifact-shelf: ARTIFACT_SHELF_NO_DELETE is set, so this command does not delete (nothing has been deleted)\n"
    );
}

#[test]
fn 英語で_無いページは_置き場の文を英語の枠に入れて出す() {
    // 本物の server: CLI の枠（何をしようとしたか・状態の数・誤りの種類）も、サーバーの文も英語
    // （CLI は `Accept-Language: en` で頼み、サーバーは頼みの言語で文を返す）。
    let s = Server::start();
    let ran = en(&s.url, &["page", "view", "p/AI-22/plan-9"]);
    assert_eq!(ran.code, 1);
    assert_eq!(
        ran.stderr,
        format!(
            "artifact-shelf: Cannot read the page: {}/p/AI-22/plan-9.html (404 NotFound): That page does not exist\n",
            s.url
        )
    );

    // 生成した操作の誤りも、同じ枠。
    let ran = en(&s.url, &["page", "reply", "p/AI-22/plan-9", "--waiting"]);
    assert_eq!(ran.code, 1);
    assert_eq!(
        ran.stderr,
        format!(
            "artifact-shelf: Cannot set the reply state: {}/p/AI-22/plan-9.html (404 NotFound): That page does not exist\n",
            s.url
        )
    );

    // サーバーが英語で返す誤り（CLI は `Accept-Language: en` で頼む）は、英語の枠にそのまま入る。
    let (url, heads) = canned(
        "HTTP/1.1 404 Not Found\r\nX-Amzn-Errortype: NotFound\r\nContent-Type: application/json\r\nContent-Length: 35\r\nConnection: close\r\n\r\n{\"message\":\"There is no such page\"}",
    );
    let ran = en(&url, &["page", "view", "p/AI-22/plan-9"]);
    assert_eq!(ran.code, 1);
    assert_eq!(
        ran.stderr,
        format!(
            "artifact-shelf: Cannot read the page: {url}/p/AI-22/plan-9.html (404 NotFound): There is no such page\n"
        )
    );
    assert!(
        heads.recv().unwrap().contains("accept-language: en\r\n"),
        "Accept-Language が英語でない"
    );
}

#[test]
fn 英語で_本物の_server_の英語の誤りが_英語の枠に入る() {
    // `api` の命令は、答えの本文をそのまま stdout に出す。崩れたページの印の断り（400）の文は、サーバーが言語で出し分ける。
    // （前は 16 MiB を超える本文の 413 で見ていたが、サーバーは本文を読む前に断ってつなぎを閉じるので、送っている途中の CLI が
    // 「応えない」になる回が在った。本文を送らない頼みで見る。）
    let s = Server::start();
    let ran = run_with(&s.url, &["api", "/api/pages?nextToken=ff"], EN, None);
    assert_eq!(ran.code, 1, "{}", ran.stderr);
    assert!(
        ran.stdout.contains(
            "Cannot read nextToken (pass the nextToken from the previous answer unchanged)"
        ),
        "{}",
        ran.stdout
    );
    assert_eq!(
        ran.stderr,
        "artifact-shelf: The page store returned 400 ValidationException: GET /api/pages?nextToken=ff\n"
    );
    no_japanese(&ran.stdout);
}

#[test]
fn 英語で_使い方の誤り() {
    let s = Server::start();
    for (args, want) in [
        (
            &["page", "view", "bad"][..],
            "artifact-shelf: Write a page URL or <project>/<key>/<kind>-<number>: bad\n",
        ),
        (
            &["file", "view", "bad"],
            "artifact-shelf: Write a file URL or <project>/<key>/files/<stem>-<number>.<ext>: bad\n",
        ),
        (
            &["page", "delete"],
            "artifact-shelf: Write the URL of a page to delete, or --project <NAME> [--key <KEY> [--kind <KIND>]]\n",
        ),
        (
            &["page", "list", "-p", "a b"],
            "artifact-shelf: A project name is letters, digits, and . _ - up to 255 characters: a b\n",
        ),
        (
            &["api", "api/pages"],
            "artifact-shelf: The path must start with / (such as /api/pages): api/pages\n",
        ),
    ] {
        let ran = en(&s.url, args);
        assert_eq!((ran.code, ran.stderr.as_str()), (2, want), "{args:?}");
        assert_eq!(ran.stdout, "", "{args:?}");
    }
    let ran = en("ftp://127.0.0.1", &["status"]);
    assert_eq!(
        (ran.code, ran.stderr.as_str()),
        (
            2,
            "artifact-shelf: The page store URL must start with http:// (only a page store on this Mac is supported): ftp://127.0.0.1\n"
        )
    );
}

#[test]
fn 英語で_status_と_応えない置き場() {
    let s = Server::start();
    let version = env!("CARGO_PKG_VERSION");
    let ran = en(&s.url, &["status"]);
    assert_eq!(ran.code, 0, "{}", ran.stderr);
    assert_eq!(
        ran.stdout,
        format!(
            "Page store: {} (alive)\nServer version: {version}\nartifact-shelf version: {version}\n",
            s.url
        )
    );

    let url = closed_url();
    let ran = en(&url, &["status"]);
    assert_eq!(ran.code, 3);
    assert!(
        ran.stderr.starts_with(&format!(
            "artifact-shelf: The page store ({url}) does not respond: "
        )),
        "{}",
        ran.stderr
    );
    no_japanese(&ran.stderr);
}

#[test]
fn 日本語で_行をまたぐ出力の並びは_鍵へ移す前と同じ() {
    let s = Server::start();
    let version = env!("CARGO_PKG_VERSION");
    let ran = s.run(&["status"]);
    assert_eq!(
        ran.stdout,
        format!(
            "置き場: {}（生きている）\nサーバーの版: {version}\nartifact-shelf の版: {version}\n",
            s.url
        )
    );

    let page = s.place("p", "AI-22", "plan", TPM, &html("計画", "一"));
    let url = format!("{}{page}", s.url);
    let ran = s.run(&["page", "delete", &url]);
    assert_eq!(
        ran.stdout,
        format!(
            "消すページ（1 枚。戻せない。まだ消していない）:\n{url}\t計画\n消すには、同じ命令に --yes を付ける\n"
        )
    );

    let file = s.place_file(
        "p",
        "AI-22",
        &format!("name=shot.png&{TPM}"),
        "image/png",
        PNG,
    );
    let url = format!("{}{file}", s.url);
    let ran = s.run(&["file", "delete", &url]);
    assert_eq!(
        ran.stdout,
        format!(
            "消す file（1 個。戻せない。まだ消していない）:\n{url}\t{} bytes\n消すには、同じ命令に --yes を付ける\n",
            PNG.len()
        )
    );

    // 続きの知らせ（stderr）。
    s.place("p", "AI-23", "plan", TPM, &html("計画", "一"));
    s.place("p", "AI-23", "plan", TPM, &html("計画", "二"));
    let ran = s.run(&["page", "list", "-p", "p", "-k", "AI-23", "-L", "1"]);
    assert!(
        ran.stderr
            .starts_with("artifact-shelf: 続きがある（次のページは、同じ命令に --next-token ")
            && ran.stderr.ends_with(" を付けて打つ）\n"),
        "{}",
        ran.stderr
    );
}
