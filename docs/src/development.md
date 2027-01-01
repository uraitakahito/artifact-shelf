# 開発

| ファイル | 中身 |
|---|---|
| `crates/server/` | server（package と binary `artifact-shelf-server`）。image（`Containerfile`）に `/artifact-shelf-server` の名で入る |
| `crates/server/src/main.rs` | 起こす binary。設定を読む・起こす・止める |
| `crates/server/src/lib.rs`・`guard.rs` | 道筋（生成した骨と手の道を 1 つの Router に並べる）と、同じ host の中からの要求だけを受ける守りの層 |
| `crates/server/src/db.rs` | 接続・移行・SQL。ほかのバージョンの server の DB を断る所も |
| `crates/server/src/pages.rs`・`files.rs`・`list.rs`・`search.rs`・`marks.rs`・`remove.rs`・`facets.rs` | ページと file を置く・探す・印を書く・消す・絞り込みの候補を数える・ページを見たレビューを探す・受ける file の種類を返す（生成した操作の handler）と、ページの本文・file の中身を返す道 |
| `crates/server/src/castlist.rs` | 置かれる時に、送り手を castlist に聞く（castlist の定義から作った client で。1 秒まで待つ）。聞く先の設定を読む |
| `crates/server/src/hand.rs` | 手の道の DB のバックアップ（`GET /api/backup`）と記録（`GET /api/logs`） |
| `crates/server/src/events.rs` | 新着の push（SSE） |
| `crates/server/src/text.rs` | HTML から題と検索用の字を取り出す |
| `crates/server/locales/`・`crates/cli/locales/` | 外に出す文（誤りの文・CLI の help と出力）の、日本語と英語の file。引くのは `crates/server/src/i18n.rs`・`crates/cli/src/i18n.rs`（下の「外に出す文」） |
| `crates/server/migrations/` | 表を作る SQL（起きる時に、まだ当てていない物を当てる）。できる表は [DB の作り](db.md) |
| `crates/cli/` | 人が打つ CLI（package と binary `artifact-shelf`。[CLI](cli.md)）。`crates/artifact-shelf-client/` で呼ぶ。release に付く。試験は、同じ commit の server を起こして打つ |
| `model/`・`ci/gen.sh` | API の Smithy の定義と、そこから crate を作る script（下の「定義と生成」） |
| `crates/artifact-shelf-sdk/`・`crates/castlist-client/`・`crates/artifact-shelf-client/` | 定義から作った server の骨と、castlist を呼ぶ crate と、artifact-shelf を呼ぶ crate（CLI が使う）。手で直さない |
| `e2e/` | この本を、本物の browser で見る試験（Playwright・TypeScript）。image にも CLI にも入らない。流し方は下の「この本を直す」の「本の試験」 |
| `Containerfile`・`.dockerignore` | image の作り方（静的な binary を、空の image に 1 つだけ置く）と、build の中に入れる物 |
| `ci/` | 出す image と、release に付ける CLI に、入ってよい物だけが入っているか・動くかを見る script と、その決まり。release が image を置く前に、同じ tag が無いかを確かめる script（`ci/check-image-absent.sh`。試験は `ci/test-check-image-absent.sh`）と、build の前に元の image を取る script（`ci/pull-base-image.sh`。試験は `ci/test-pull-base-image.sh`）と、この本を build する script（`ci/docs-build.sh`）もここ |
| `docs/` | この本（mdBook）。原文は `docs/src/` の日本語で、`docs/src/api.md` が、呼ぶ側との API の仕様。直し方は下の「この本を直す」 |
| `.claude/roles/config.jsonc` | `roster` に向けた、環境 `artifact-shelf` の宣言 |

Rust は `rustup` で入れる（Homebrew の `rust` は `rust-toolchain.toml` を読まない）。バージョンは `rust-toolchain.toml` が決め、この repo の中で `cargo` を打つと、そのバージョンが入って使われる。

Rust のバージョンを上げる時は、`Containerfile` の build の段の image（`rust:<バージョン>-alpine`）の tag と digest も一緒に替える。この image は、Docker Hub でなく ECR Public（`public.ecr.aws/docker/library/rust`。Docker の公式の image の写し）から取る。digest は `docker buildx imagetools inspect public.ecr.aws/docker/library/rust:<バージョン>-alpine` の `Digest`。CI の job `image` と release の `check` は、この image を `ci/pull-base-image.sh` で先に取る。registry との通信が切れたら 4 分まで間を空けて取り直し、ECR Public が `toomanyrequests: Data limit exceeded`（送り元の IP の月の上限。login 無しで 500 GB。GitHub の runner は IP を共用する）で断った時と、取り直しを使い切った時は、同じ digest を予備の `mirror.gcr.io/library/rust`（Google の、Docker Hub の公式の image の写し）から取り、`--build-context` で FROM を差し替えて build する（AI-123）。予備は写し（cache）で、古い digest やまだ写していない digest を持たないことがあるので、バージョンを上げたら `docker buildx imagetools inspect mirror.gcr.io/library/rust@<digest>` が同じ digest を返すかも見る。

CI の job `advisories` の cargo-deny は、release の binary をバージョンと checksum で固定して置く。上げる時は `.github/workflows/ci.yml` の `CARGO_DENY_VERSION` と `CARGO_DENY_SHA256` を一緒に替える（checksum は、[cargo-deny の release](https://github.com/EmbarkStudios/cargo-deny/releases) に付いている `…-x86_64-unknown-linux-musl.tar.gz.sha256` の値）。どちらも自動では上がらない（この repo は Dependabot を使っていない）。

```sh
brew install rustup                              # keg-only。PATH に /opt/homebrew/opt/rustup/bin を足す
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
ARTIFACT_SHELF_DB=/tmp/pages.db ARTIFACT_SHELF_LISTEN=127.0.0.1:18801 cargo run --bin artifact-shelf-server   # 手元で起こす
```

GitHub Actions でも同じ順に流す（`.github/workflows/ci.yml`）。試験は、試験ごとに一時の DB を作る。workflow の `image` は、`Containerfile` を arm64 の runner で build し、[image に入る物](release.md#image-に入る物) を確かめ（`ci/check-image.sh`）、空の image の中で起きて API で置いて読めること・断る答えが restJson1 の形であること・止める合図で終わること・起こし直しても残ることを見る（`ci/smoke-image.sh <image>`）。終わりに、出した v1.0.0 の image（digest で固める）が書いた volume を、この image で開いて読めるかも見る。release の workflow も、同じ 2 つを push の前に流す。workflow の `cli` は、release に付ける CLI（macOS・arm64）を、出す時と同じ script（`ci/build-cli.sh`）で、Linux（arm64）の runner で作る（zig と cargo-zigbuild。バージョンと sha256 は `ci/cli-cross-tools.txt` で固める）。binary の形・つながる library・バージョン・秘密の走査を確かめ（`ci/check-cli.sh`）、同じ source から作った Linux の binary を同じ commit のサーバーに向けて打ち、tar を作って中身を見る（`ci/pack-cli.sh`。許しの文の一覧は `ci/about-cli.sh`）。release の `check-cli` も同じ段を流す。GitHub の macOS の runner は取り合いで、付かずに止まることがあるので（2026-12-23 の毎日の回が、15 分待っても runner が付かずに取り消された）、2026-12-23 から使わない（前は毎日 1 度、macOS の runner で見ていた）。Linux では macOS の binary を動かせないので、本物の Mac で CLI が動くかは、どの workflow も見ない。

API の形（URL・引数の名・JSON の欄）を変える時は、定義（`model/model/artifact-shelf.smithy`）を直す。壊す変わり（前からある呼ぶ側が困る変わり）は、CI の `ci/gen.sh --diff` が落とす（下の「定義と生成」と、[API の仕様](api.md) の「共通の決まり」の「バージョン」）。変えたら、`roster page`（roster の `cli/src/commands/page.ts`）と、その偽の置き場（`cli/test/helpers.ts` の `FakeStore`）も合わせて直す。roster の CI が、この repo の決めたバージョンに向けて、つなぎの試験を流す。

- **SQL**: SQL は動く時に組む形（`query`・`query_as`）だけを使うので、build の時の検査の file（`.sqlx/`）は要らない。
- **当てた移行の SQL は変えない**: 動いている DB が、当てた SQL の中身を覚えている。表を変える時は `crates/server/migrations/` に次の番号の file を足し、`crates/server/tests/migrations.rs` の `UNRELEASED` に名を足す（出したら `RELEASED` に移し、SHA-256 を書く）。出した file が 1 byte でも替わるか、どちらにも名指さない file があると、試験が落ちる。
- **表を変えたら、DB のページも直す**: 表・列・型・空を許すか・主キーと一意と索引を変えたら、同じ PR で DB のページの元（`docs/figures/` の `db.ja.archify.md`・`db.en.archify.md`・`db-erd.ja.json`・`db-erd.en.json`）を直して描き直し（下の「DB のページを描き直す」）、表を足したなら [用語集](glossary.md) も直す。`crates/server/tests/schema_doc.rs` が、移行を当てた DB と元を突き合わせ、食い違えば落ちる。
- **記録（`crates/server/src/runlog.rs`）**: 終わり方の印と、大きさで回す記録の file（[動かす](run.md) の「落ちた後に調べる」）。ここだけは、tokio の糸を塞ぐ同期の書き方をする（`panic = "abort"` で、落ちる直前の行を残すため）。上限（`LOG_FILE_MAX`・`LOG_FILES`・`RUNS_MAX`）を変えたら、「落ちた後に調べる」の表も直す。binary を起こして終わり方を見る試験は `crates/server/tests/runlog.rs` と `crates/server/tests/server.rs`（試験ごとに空の folder を作り、その中に DB を置く。記録が DB の隣の `logs/` にできるため）、本物の image での確かめは `ci/smoke-image.sh`。log に出す行は、今までの行と同じく英語の `名=値` の形で書く（頼みの言語の字を書かない。下の「外に出す文」）。
- **バージョンを上げる**: `Cargo.toml` の `[workspace.package]` の `version` を上げ（server と CLI が同じバージョンになる。`Cargo.lock` も変わる）、`CHANGELOG.md` に、API の形が替わったかを書く。
- **crate を上げる**: `.cargo/config.toml` の `global-min-publish-age` が、公開から 2 日たっていないバージョンを選ばせない（Cargo 1.100 から）。上げる時は `cargo update` → 試験 → PR。`cargo install` はこの決まりを見ないので、道具はバージョンを書いて入れる。
- **弱点と license の見張り**: workflow の `advisories` が `cargo deny --workspace check advisories licenses`（設定は `deny.toml`。workspace の member をみな見る）を、PR ごとと毎日 1 度流す。`deny.toml` に無い license の crate が入ると落ちる。許す一覧の外の license は、名指した crate 1 つだけに、訳と一緒に許す（今は server が引く `minicbor` の BlueOak-1.0.0 だけ）。
- **workflow の action**: commit の SHA で固定する（tag は後から中身が替わりうる）。
- **job の時間の上限**: workflow のどの job にも、時間の上限（`timeout-minutes`）を付ける。付けないと、runner が固まった job は落ちず、GitHub の既定の 6 時間まで「動いている」と出続ける。値は、ふだんの長さに余裕を足して決める。step でなく job に付ける（step の上限は runner が数えるので、runner ごと固まると効かない）。
- **main を守る決まり**: GitHub の ruleset「mydefault」（Settings → Rules → Rulesets）が、`main` への変更に、CI の `test`・`image`・`advisories`・`docs`・`cli`・`model` の 6 つが通っていることを求め、`main` を消す・force push するのを止める。PR は、6 つが通るまで merge できない（`roster pr merge` も、通るまで断られる）。この ruleset には bypass できる人がいない（repo の admin も）ので、`main` への直の push も、6 つが通った commit でなければ止まる。workflow の job の名を変えたら、ruleset の check の名も合わせて直す（合わないと、PR がいつまでも merge できない）。急ぎで通したい時（CI の外の障害で必須の check が通らない など）は、HUMAN が自分の terminal で `gh api -X PUT repos/uraitakahito/artifact-shelf/rulesets/28610949 -f enforcement=disabled` で ruleset を一時に止め、通したい 1 本を merge したら、すぐ `-f enforcement=active` で戻し、`gh api repos/uraitakahito/artifact-shelf/rulesets/28610949 --jq .enforcement` が `active` を出すのを見る（止めている間は、どの PR も check 無しで merge できる、main を消す・force push する止めも外れる。メンバーは打たない）。

## 定義と生成

API は Smithy の定義から作る。server は定義から作った骨（`crates/artifact-shelf-sdk/`）に処理を入れた物で、image（`Containerfile` は `-p artifact-shelf-server` だけを作る）に入る（[release を出す](release.md)）。形の決まりは [API の仕様](api.md)。

- 定義は `model/model/artifact-shelf.smithy`。共通の形 `ai.common` と castlist の定義は、castlist の release の tag から取った `model/castlist/`（tag と digest は `ci/gen.sh` の 1 か所。手で直さない）。
- 生成した crate（`crates/artifact-shelf-sdk/`・`crates/castlist-client/`・`crates/artifact-shelf-client/`）は `ci/gen.sh` が作る。**手で直さない**。定義を替えたら `ci/gen.sh` を流し、作り直した物も同じ commit に入れる。workspace の member だが、既定の命令（`default-members`）の外。中の protocol の試験は `cargo test --locked -p artifact_shelf_sdk`・`-p castlist_client`・`-p artifact_shelf_client` で流す。定義の例の引数の値は、呼ぶ側が逃がす字（`:` など）を `%3A` と逃がして書く（逃がさずに書くと、呼ぶ側の crate の試験が合わずに落ちる。server の骨の試験は、逃がしを戻してから比べるので、どちらでも通る）。
- 生成器のバージョンは `model/smithy-build.json`（Maven の物）と `ci/gen.sh`（Smithy の CLI と digest）に書く。`smithy-build.json` に名指した Maven の物は、公開から 2 日たっていなければ `ci/gen.sh` が断る。
- 生成器とその依存の jar は、`model/smithy-lock.json`（`smithy lock` が書く一覧と sha1）のとおりに `ci/gen.sh` が取って確かめ、Smithy の CLI に classpath で渡す（Smithy の CLI に Maven で依存を解かせない）。`smithy-build.json` の Maven の物か取り先を替えたら、`ci/gen.sh --lock` で一覧を作り直し、一緒に commit する。
- Maven の物（pom の見出しと jar）の取り先は、`model/smithy-build.json` の `maven.repositories` の並び（1 番目が Google の Maven Central のミラー、2 番目が Maven Central）。`ci/gen.sh` はこの順に聞く。ミラーは Maven Central のような 429 を返さないが、写しが数時間遅れるので、まだ無い物（404）は Maven Central から取る。404 のほかで落ちた取り先は、その run の間はもう聞かない。jar の sha1 が一覧と違えば、次の取り先へは進まずに止まる。`ci/gen.sh` は終わりに、取り先ごとに取った jar の数を出す（t-24ys）。
- CI の job `model` が `ci/gen.sh --check`（取った定義が digest と合い、作り直した物が入れてある物と同じか）と `ci/gen.sh --diff`（定義の入った最新の release（rc を除く）から壊す形に変わっていないか）と `ci/test-gen-diff.sh`（その確かめが、必須の項目を足す・型を替える・操作を外すを止めるか。castlist から取った定義は、`ai.castlist` の並べ替えだけを通すか。`CASTLIST_TAG` を上げた時は、castlist の定義の差を比べず、use する `ai.common` の形の中身の替わりを止めるか）を流す。わざと壊す時は、同じ PR で `Cargo.toml` のバージョンの大きい数（0.x の間は 2 つ目の数）を上げる（上げていれば比べずに通す）。castlist から取った定義の `ai.castlist` の項目の並べ替え（`ChangedMemberOrder`）だけは、`model/model/diff-suppressions.smithy` で外す（restJson1 の JSON には効かず、artifact-shelf の API でもない）。その file は消さない（release の tag に入った後に消すと `RemovedMetadata` で落ちる。外すのをやめる時は `metadata suppressions = []` にする）。`CASTLIST_TAG` を上げた時（比べる tag と違う時）は、tag の側の `model/castlist/` を今の物に置き換えて比べ、castlist の定義の差は比べない（castlist のバージョンと review で見る。castlist 5.0.0 が消した操作や型は ERROR で、suppressions で外せない）。置き換えで見えなくなる差のうち、自分の定義が `use` する `ai.common` の形と、それが参照する形（1 段だけ）は、2 つの tag の `common.smithy` の定義の字（doc の行を除く）を比べ、違えば落とす（artifact-shelf の API に出る差のため）。
- server の試験は `crates/server/tests/`、CLI の試験は `crates/cli/tests/`。試験だけの commit を先に作り、落ちるのを見てから実装を足す。

## 外に出す文

サーバーの API の誤りの `message` と使い方の 1 行、CLI の help と出力の字は、コードに字で書かず、言語ごとの file（[Fluent](https://projectfluent.org/)。日本語と英語）に置き、文の鍵（[用語集](glossary.md)）で引く。file は、build の時に binary に埋める（`fluent-templates`。image にも CLI の tar にも、file は足されない）。言語の決まりは、[API の仕様](api.md) の「共通の決まり」と [CLI](cli.md) の「言語」。

| 物 | サーバー | CLI |
|---|---|---|
| 文の file | `crates/server/locales/{en,ja}/main.ftl` | `crates/cli/locales/{en,ja}/main.ftl` |
| 引く所 | `crates/server/src/i18n.rs` の `text("<key>")`・`text_with("<key>", &[("<name>", &value)])` | 出力の字は `crates/cli/src/i18n.rs` の `text`・`text_with`。help の字は、`crates/cli/src/help.rs` が命令の木から文の鍵を作って差し替える |
| 文の鍵の名 | `<所>-<中身>`（`page-not-found`・`guard-host`。英小文字・数字・`-`）。どの操作にも共通の物（`internal`・`busy`）と使い方の行（`usage`）は、頭を付けない | help は `help-<命令の道>`・`help-<命令の道>-<引数>`（いちばん上の命令の説明は `help-artifact-shelf`、その引数は `help-<引数>`: `help-url`・`help-lang`）、引数の値の名は `value-<引数>`、選ぶ値の説明は `choice-<値の型>-<値>`。出力は `out-<中身>` |
| 言語が決まる時 | 頼みごと。`Accept-Language` から決めた言語が、その頼みを捌く間だけ届く（tokio の `task_local`） | 起こす時に 1 度（`crates/cli/src/lang.rs` の `decide`） |
| 日本語の字の写し | `crates/server/tests/locales.rs` の `JA` | 出力は `crates/cli/src/i18n.rs` の `JA_OUTPUT`、help は `crates/cli/tests/fixtures/help/ja/` |

- **文を足す**: 日本語と英語の 2 つの file に、同じ文の鍵と同じ値の名（`{ $name }`）で 1 行ずつ足し（文は 1 行に書く）、コードから `text(…)`・`text_with(…)` で引く。文の鍵は、`text(` のすぐ後ろに字でじかに書く（試験が、コードの文の鍵と file の文の鍵を突き合わせる。引かない文の鍵が file に残っても落ちる）。
- **CLI の help の字を足す**: 命令・引数を足すと、文の鍵は命令の道と引数の id から機械で決まる（`page put` の `--kind` は `help-page-put-kind`。id の `_` は `-`）。コードに文の鍵は書かず、2 つの file にその名で足す（無いと、`crates/cli/src/help.rs` の試験が落ちる）。日本語の help の写し（`fixtures/help/ja/`）も足す。
- **サーバーは、答えを返す前に字にする**: 言語が届くのは頼みを捌く間だけなので、文を作る所でそのまま `text(…)` を呼び、答え（Response）に入れる。頼みの外（起こす binary の使い方の行）は、環境の言語を `i18n::from_env` で決めて `text_in` で引く。
- **名詞を埋めて文を組まない**: 言語で語順が違うので、「{検索}の nextToken ではない」「castlist に聞けない（{訳}）」のような文は、種類ごとに文を分ける（サーバーの `token.rs`・`castlist.rs` の `Unreachable`）。欄の名・id・URL・時刻・数は、値として埋めてよい（数も字にして入れる。桁の区切りは付けない）。
- **日本語の字を替える時は、写しと CHANGELOG を一緒に直す**: roster は、誤りの文と CLI の出力をメンバーにそのまま出し、「castlist に登録の無い送り手」の文は字の頭で見分けている。日本語の字を替える時は、上の表の「日本語の字の写し」と `CHANGELOG.md` を一緒に直す（写しと違うと、試験が落ちる）。
- **記録（log）に、頼みの言語の字を書かない**: 記録は、頼みの言語に依らない決まった英語の字で書く（castlist に聞けない訳は、答えの文 `Unreachable::message` と記録の字 `Unreachable::log` を別々に作る。訳の file の文が要る時は `text_in(Lang::En, …)`）。起こす時の誤り（DB を開けない・移行に落ちた・設定の誤り）だけは、運ぶ人が読む物として日本語のまま（訳の file を通らない）。
- **試験**: サーバーは `crates/server/tests/locales.rs`（日英の文の鍵と値の名のそろい・英語の文にかなと漢字が無い・コードが引く文の鍵が在り使わない物が無い・日本語の字の写し）と `crates/server/tests/i18n.rs`（言語の決まり）。ほかの試験の共通の送り方（`tests/common` の `App::send`）は日本語を頼み、言語を付けない頼みを見る時は `App::send_raw` を使う。CLI は `crates/cli/src/help.rs`・`i18n.rs` の単体の試験（同じ突き合わせ）と、`crates/cli/tests/help.rs`（help の言語と写し）・`crates/cli/tests/output.rs`（出力の言語）。
- **言語を足す**: `locales/<言語>/main.ftl` を足し、サーバーは `i18n.rs` の `Lang` と `negotiate` に、CLI は `lang.rs` の `Lang` に足す。

## この本を直す

この本は [mdBook](https://rust-lang.github.io/mdBook/) で作り、release の tag（`v*`）を打った時に、release の workflow が image と CLI を置けた後で、workflow（`.github/workflows/docs.yml`）が GitHub Pages に出す（[release を出す](release.md) の 6）。PR と main への push では、build できるか・英語の訳が原文と合っているか・作った本が browser で動くか（下の「本の試験」）を見る（job の名は `docs`）。

| ファイル | 中身 |
|---|---|
| `docs/book.toml` | 本の設定。組み込みの検索は切ってある（日本語が引けないため） |
| `docs/src/` | 原文（日本語）。目次は `SUMMARY.md`。語の決まりは `glossary.md`（用語集） |
| `docs/po/en.po` | 英語の訳。原文の段落・表の升・コードの塊ごとに 1 項 |
| `docs/theme/site.js`・`site.css` | 上の帯に足す、言葉の切り替えと検索の枠 |
| `docs/pagefind.yml` | 検索（[Pagefind](https://pagefind.app/)）の索引に入れる物 |
| `docs/mermaid.min.js`・`mermaid-init.js` | 図（Mermaid）を描く script。`mdbook-mermaid install docs` が置いた物 |
| `ci/docs-po.sh` | `en.po` を原文に合わせる。`--check` を付けると、合っているかを見るだけ |
| `docs/figures/` | DB のページ（[DB の作り](db.md)）の元（Archify の explainer の Markdown と ERD の JSON。日本語と英語）と、描いた HTML（`db.ja.html`・`db.en.html`） |
| `ci/docs-figures.sh` | DB のページを元から描く。`--check` を付けると、描いた物が元の今の中身から描いた物かを見るだけ（CI も流す） |
| `ci/docs-build.sh` | 日本語の本を `docs/book/` に、英語の本を `docs/book/en/` に作り、検索の索引を `docs/book/pagefind/` に作る（`--no-index` を付けると索引だけを作らない。pagefind の無い手元で、roster の `roster push` が push の前に流す形）。mdbook は `ci/mdbook-build.sh` で流す |
| `ci/mdbook-build.sh` | `mdbook build` を流し、作る間に ERROR・WARN の行が出たら落とす（mdbook は、include の先の file が無くても ERROR の行を出すだけで exit 0 で終わるため。SUMMARY.md に在って file の無い章は、`book.toml` の `create-missing = false` で mdbook が落ちる）。`ci/docs-build.sh` が、mdbook build の代わりに呼ぶ |
| `ci/test-mdbook-build.sh` | 上の script の試験。偽の mdbook で、ERROR・WARN の行と exit を見る（CI の job `test`）。`--with-mdbook` を付けると、本物の mdbook で、欠けた本の写し（include の先が無い・章の file が無い）を `ci/docs-build.sh` が落とすかも見る（job `docs` と、push の前の確かめ） |

道具は、workflow の `env` に書いたバージョンを入れる（上げる時は、workflow のバージョンと checksum を一緒に上げる）。

```sh
cargo install mdbook@0.5.4 mdbook-mermaid@0.17.1 --locked
cargo install mdbook-i18n-helpers --locked \
  --git https://github.com/google/mdbook-i18n-helpers --rev b202ae5b952e8f5fd3df72021af6f8c94463636e
brew install pagefind gettext
ci/docs-build.sh
python3 -m http.server -d docs/book
```

`ci/docs-build.sh` が本を `docs/book/` に作る。最後の行で配り、`http://localhost:8000/` で見る。

- **mdbook-i18n-helpers は commit を名指して入れる**: 公開済みの 0.4.0 は、訳した本で囲み（`> [!WARNING]` など）を崩す。直し（[#344](https://github.com/google/mdbook-i18n-helpers/pull/344)）を含むバージョンが出たら、バージョンの名指しに替える。
- **原文を直したら、同じ PR で英語も直す**: `ci/docs-po.sh` を流すと、足した段落が `docs/po/en.po` に空の訳で入り、変えた段落に `#, fuzzy` の印が付く。空の所と印の所を訳し、印の行を消す。`ci/docs-po.sh --check` が通れば済み（CI も同じ検査を流す。原文にあって訳に無い段落・`fuzzy` の残り・訳に残った日本語があると落ちる）。
- **コードの塊**: 訳に出るのは、コードの中の註（`#` の行）と、引用符の中の字だけ。命令の中の置き換えの名は訳せないので、`<version>` のように英字で書く。行の後ろに付けた註は、取り出されないことがある（`ci/docs-build.sh` が、英語の本に日本語が残っていれば落ちる）。
- **訳さない物も `msgstr` に書く**: 命令・URL だけの項は、原文をそのまま写す。link の先の file の名（`run.md` など）は変えない。見出しを指す `#…` は、英語の本では見出しの id が訳した題から作られるので、訳した見出しの id に書き替える（`release.md#image-に入る物` → `release.md#what-goes-into-the-image`）。
- **語を足す・替える**: 先に [用語集](glossary.md) を直し、文書・註・code の名をそれに合わせる。「使わない言い方」が文書と code に戻っていないかは、試験（`crates/server/tests/terms.rs`）が見る。
- **章を足す**: `docs/src/` に file を置き、`SUMMARY.md` に 1 行足す。CLI の章は `docs/src/cli.md`（「使う」の節の、動かす と API の仕様 の間）。
- **repo の file を指す link**: 本の外の file（`CHANGELOG.md` など）は、GitHub の URL で書く。章どうしは、`run.md` のように file の名で書く。
- **本の試験**: `e2e/docs-tests/` の試験（[Playwright](https://playwright.dev/)・TypeScript）が、作った本を本物の browser で開き、どの章も開いて console に誤りが無いこと・図が描けること・検索の枠が開いて日本語と英語の語が当たること・言葉の切り替えで同じ章へ移ることを見る。`ci/docs-build.sh` の後に、`e2e/` で `pnpm test:docs` を打つ（下の塊）。Node が要るのは `e2e/` の中だけで、image にも CLI にも入らない。CI では job `docs` が流す。章を足したら、`e2e/docs-tests/docs.spec.ts` の章の一覧にも足す（目次と合わないと落ちる）。

  ```sh
  cd e2e
  pnpm install --frozen-lockfile
  # 初めの 1 度だけ。試験用の Chromium を入れる
  pnpm exec playwright install chromium
  pnpm test:docs
  # この環境の Chrome を使う（Chromium を入れなくてよい）
  ARTIFACT_SHELF_E2E_CHANNEL=chrome pnpm test:docs
  ```

- **Node の依存**: 依存は `@playwright/test` の 1 つで、バージョンは `e2e/package.json` にそのまま書く（`^` を付けない）。`pnpm-lock.yaml` を commit し、CI は `--frozen-lockfile` で入れる。`pnpm-workspace.yaml` の `minimumReleaseAge` が、公開から 2 日たっていないバージョンを入れさせない。弱点は、workflow の `advisories` が `pnpm audit` で、PR ごとと毎日 1 度見る。バージョンは手で上げる（Playwright を上げると browser も替わるので、試験が通るのを見る）。`package.json` のバージョンを書き替え、`pnpm install` → 試験 → PR。
- **図**: ```` ```mermaid ```` の塊で書く。構文を間違えても build は通る。描けるかは、本の試験が見る（図のある章は `docs.spec.ts` の `FIGURES` に並べる。図を足した章は、そこにも足す）。
- **検索と言葉の切り替え**: `docs/theme/site.js` は、mdBook の画面の `#mdbook-menu-bar` と `path_to_root` に頼っている。mdBook を上げても検索の枠が開くこと・言葉が切り替わることは、本の試験が見る。

## DB のページを描き直す

[DB の作り](db.md) の表と結びは、[Archify](https://github.com/tt-a1i/archify) の explainer（1 つの file で閉じた、操作できるページ）にしてある。元は `docs/figures/` に置き、描いた HTML も同じ所に commit する（Pages に出す時に node と Archify を要らなくするため）。`ci/docs-build.sh` が、日本語を本の `figures/db.html` に、英語を英語の本の `figures/db.html` に置く。

| ファイル | 中身 |
|---|---|
| `docs/figures/db.ja.archify.md`・`db.en.archify.md` | ページの文。題と初めの段落が上の答え、箇条が理由、`## 題 {#id}` が 1 つのパネル。表ごとのパネルは、見出し・列の表・「主キー:」「一意:」「索引:」の行の形を崩さない（`schema_doc.rs` が読む） |
| `docs/figures/db-erd.ja.json`・`db-erd.en.json` | 表どうしの結びの図（ERD）。表・列・キーと、結び（実線は外部キーか `rowid`、点線は同じ値で結ぶだけ） |
| `docs/figures/db.ja.html`・`db.en.html` | 描いた物。手で直さない |

描くには node と、`ci/docs-figures.sh` の `ARCHIFY_VERSION` のバージョンの Archify が要る（手元だけ。image にも CLI にも入らない）。

```sh
git clone --depth 1 --branch v3.3.5 https://github.com/tt-a1i/archify.git /tmp/archify
# 元を直したら、誤りが無いかを見る
node /tmp/archify/archify/bin/archify.mjs validate explainer docs/figures/db.ja.archify.md --quality showcase
node /tmp/archify/archify/bin/archify.mjs validate erd docs/figures/db-erd.ja.json --quality showcase
# 描き直す（日本語と英語の両方）
ARCHIFY=/tmp/archify/archify/bin/archify.mjs ci/docs-figures.sh
```

- **描いた物の 2 行目の注**: `ci/docs-figures.sh` が、元の Markdown と、それが読む ERD の JSON の hash を書く。CI（job `docs`）の `ci/docs-figures.sh --check` が、この注と元の今の中身を比べ、元を直して描き直していなければ落ちる。
- **日本語と英語をそろえる**: 2 つの元は、パネルの id（`#pages` など）と表の中身をそろえる。英語は、列の表の「空」を `no`・`yes`、「主キー:」「一意:」「索引:」を `Primary key:`・`Unique:`・`Index:` と書く。本の `docs/po/en.po` は通らない（このページは mdBook の外）。
- **ページの中の link**: Archify は、文の中の link に `https://` の URL しか受けない。本の章は `https://uraitakahito.github.io/artifact-shelf/<章>.html`（英語は `/en/` の下）で書く。
- **ページの操作の言葉**: Archify は日本語の画面の字を持たないので、日本語のページでも、図の操作と枠の字（Answer・Sources など）は英語になる。
- **図の幅**: ERD は表を 2 列に並べ（`row`・`col`）、ページの中の図が読める大きさの字のまま画面の幅に収まるようにしてある。Archify は、図の字が小さくなり過ぎる時は図を縮めず、「拡大表示で見て」の注意を出す。表を足したり並べ替えたりする時も、横に 3 つ以上並べない。
- **本の試験**: `e2e/docs-tests/docs.spec.ts` が、日本語と英語の本から DB のページを開き、言葉・図・表ごとのパネルがあることと、console に誤りが無いことを見る。幅 1280・1440・1920 px の画面で、ページの中の ERD が収まる（上の注意が出ない）ことも見る。
