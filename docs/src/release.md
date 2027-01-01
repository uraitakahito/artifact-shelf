# release を出す

image と、release に付ける CLI の binary は public で、だれでも取って中を見られる。**出すのは release の workflow（`.github/workflows/release.yml`）だけ**で、手元から `push` せず、release に file を手で付けない（手元の build には、commit していない file と、自分の home の path が入りうる）。

1. `Cargo.toml` の `[workspace.package]` の `version` を上げ、`CHANGELOG.md` に節を足す PR を merge する。
2. main のその commit に tag を打って push する: `git tag v<version>` を打ち、別の回に `roster push --tag v<version>` で push する（roster のメンバーは素の `git push` を打たない。`roster push --tag` は tag の commit が origin の main に在る時だけ push する）。HUMAN が自分の terminal で打つ時は `git push origin v<version>`。
3. workflow の `check` が、tag とバージョンが合うか・image の中身の一覧・設定・秘密の走査（下の「image に入る物」）・動くかを見る。`check-cli` が、CLI の binary の形・つながる library・バージョン・秘密の走査（下の「release に付ける CLI に入る物」）・動くかを見る。**1 つでも落ちれば、`push` は動かず、image も CLI も出ない。**
4. `push` が、確かめたその image（作り直さない）を `ghcr.io/uraitakahito/artifact-shelf:v<version>` に置き、release に digest と中身の一覧を書き、確かめたその CLI の tar と checksum を付ける。置くのは、同じ tag が ghcr.io に無いと確かに分かった時だけ（`ci/check-image-absent.sh`）。もうあれば止め、あるか無いかを聞けない時も、3 度聞いてから何も置かずに止める。
5. release の中身の一覧が「`artifact-shelf-server`・空の `data`・`licenses`（file 7 つ。下の「image に入る物」）だけ」であることと、付いた file が `artifact-shelf-v<version>-aarch64-apple-darwin.tar.gz` とその `.sha256` の 2 つだけであることを見る（この時、image も CLI ももう public。違っていたら、すぐ下の「機微な物が出てしまった時」をする）。
6. `push` が通ると、release の workflow の job `docs` が docs の workflow（`.github/workflows/docs.yml`）を呼び、tag の commit の本を GitHub Pages（https://uraitakahito.github.io/artifact-shelf/）に出す。release の run で、job `docs / deploy` が skipped でなく通ったことを見る（deploy の if が偽になると、job は skipped で run は緑になる）。`check`・`check-cli`・`push` が落ちれば本は出ず、公開した本は前のバージョンのまま。tag の push だけでは、本は出ない。
   - 落ちたのが `docs` だけなら、`gh run rerun <release の run の id> --failed` で落ちた job だけを流し直す。
   - `push` が、同じ tag の image が「在るか無いかを決められない」で落ちた時は、まだ何も置いていない。ghcr.io が戻ってから、`gh run rerun <release の run の id> --failed` で落ちた job から流し直す。
   - `push` が image を置いた後で落ちた時は、run を流し直さない（「同じ tag がもうある」で必ず落ちる）。本は `gh workflow run docs.yml --ref v<version>` で出す（GitHub Pages の環境は `main` からの公開も許すが、`--ref main` では tag より後の main の文が出る）。
   - tag を続けて打つ時は、前の release の run が終わってから打つ（本は run の終わりに出るので、先に打ったバージョンの run が後で終わると、古いバージョンの本が残る）。
7. roster の `.artifact-shelf-version` を上げる PR を出す（つなぎの試験が、その image に向けて通る）。

- 出した tag は打ち直さない（digest が変わり、書き留めた値と合わなくなる）。直す時は、次のバージョンを出す。
- **rc**: tag に `-rc.` の付く物（`v<バージョン>-rc.<n>`。`Cargo.toml` のバージョンも `CHANGELOG.md` の節も `<バージョン>-rc.<n>`）は、GitHub の pre-release にする。作り方と確かめは、ほかの tag と同じ。
- image は `Containerfile` で作る（server の crate `crates/server`（package `artifact-shelf-server`）の binary `artifact-shelf-server` を `/artifact-shelf-server` に置く）。確かめは `ci/smoke-image.sh <image>`。smoke の終わりに、分ける前の pagetray の v1.0.0 の image（`ci/smoke-image.sh` に digest で固める）が書いた volume を、確かめる image で開いて読めるかも見る（出した移行の SQL を替えると、ここで断られる）。だから release の確かめは、ghcr.io の pagetray の v1.0.0 の image に頼る（それが消されるなら、先に smoke を替える PR を出す）。
- release に付ける CLI は `crates/cli`（package `artifact-shelf`・binary `artifact-shelf`）。
- **機微な物が出てしまった時**: GitHub の package の画面で、そのバージョンを消す。CLI の方なら、release の画面で付いた file を消す。秘密なら、すぐ替える（消しても、pull した人の手元には残る前提で動く）。直して次のバージョンを出し、`ci/` の決まりに、同じ物を止める形を足す。
- **置いた時から public**: この repo は public で、image に repo を指す label を付けて置くので、package は初めの release から、だれでも pull できる（分ける前の pagetray の v0.2.0 で確かめた。private の間に人が見る、という段は無い）。人が見られるのは、tag を打つ前だけ。だから、3 の確かめを push の前に置いてあり、決まりを緩める PR（`ci/` の file・`.dockerignore`・`Containerfile`）は、よく見てから merge する。CLI の binary も、release に付いた時から public。

## image に入る物

image は外に出す物なので、入ってよい物を決めてあり、CI（job `image` と release の `check`。どちらも `ci/check-image.sh`）が毎回確かめる。1 つでも違えば落ちる。

| 見る物 | 決まり | 書いてある所 |
|---|---|---|
| build の中に入る物 | 名指した source だけ（履歴・CI の設定・試験・手元の file は入れない） | `.dockerignore` |
| image の file | binary 1 つ（`artifact-shelf-server`）・空の `/data`・許しの文の `/licenses`（file 7 つ）だけ。layer は 3 枚 | `ci/image-contents.txt` |
| 許しの文（`/licenses`） | 第三者の crate の一覧 `artifact-shelf-server.third-party.txt`（cargo-about が build の段で `Cargo.lock` から作る）・Rust の std とその依存の `rust-std-COPYRIGHT.html`（toolchain の `COPYRIGHT-library.html`）・static に入る musl libc の `musl-COPYRIGHT`・LICENSE の file も authors も持たない crate の著作権の行の `third-party-holders.txt`・artifact-shelf の `artifact-shelf-LICENSE`・static に入る libwebp（2.3.0 から。`libwebp-sys` の crate の `vendor/` の C の source）の `libwebp-COPYING`（BSD-3-Clause）と `libwebp-PATENTS`。型どおりの文の crate が、みな authors か著作権の行を持つ | `about.toml`・`about.hbs`・`licenses/`・`ci/check-licenses.sh` |
| 設定 | 環境変数は DB の path と待ち受けの 2 つだけ。label は `org.opencontainers.image.source`・`version`・`revision` だけ。開ける port は 8080 だけ | `ci/check-image.sh` の頭 |
| binary の中の字 | home の path・mail の形・秘密の鍵や token の頭が無い。gitleaks も掛ける（source にも） | `ci/strings-deny.txt`・`ci/strings-allow.txt` |

- 許しの文の一覧は、build の段（CLI の tar は `ci/pack-cli.sh`）で `cargo about generate --frozen --fail` が作る（cargo-about は release の binary を digest で確かめて取る）。許しの式を読めない crate・`about.toml` の clarify の checksum と違う file があれば落ちる。`ci/check-licenses.sh` が落ちたら、その crate の LICENSE の file が crate の中に在れば `about.toml` に clarify を足し、無ければ upstream の LICENSE の著作権の行を `licenses/third-party-holders.txt` に足す。`deny.toml` に許しを足したら、`about.toml` の `accepted` にも足す。
- static に入る musl libc は、Rust の self-contained の musl（Rust のバージョンで決まる。Rust の source の `src/ci/docker/scripts/musl.sh` の `MUSL=`。今は 1.2.5）で、build の段の image（Alpine）の musl は link されない。Rust のバージョン（`rust-toolchain.toml` と build の段の image）を替える時は、そのバージョンの `musl.sh` を見るか、build の段で `cargo rustc --release --locked … -- --print link-args` を 1 度流して `crt1.o`・`-lc` が `…/lib/self-contained/` から来るのを見て、バージョンが替わっていれば `licenses/musl-COPYRIGHT` をそのバージョンの COPYRIGHT に替える。
- build に秘密は要らない。`Containerfile` に `ARG` を書かず、`--build-arg`・`--secret` を使わない。label は、release の workflow が `--label` で付ける 3 つだけ。
- 出どころの記録（provenance・SBOM）は付けない。付ける時は、中身を見てから。
- release の workflow は、確かめる job（書き込みの権限が無い）と、置く job（`packages: write`）に分かれている。置く job は、確かめた image の file を受け取って、そのまま置く。
- 本物の DB やそのバックアップを、この repo にも CI にも置かない（`.gitignore` と `.dockerignore` が `*.db` を外す）。
- 決まりを変える時（file を足す・通す字を足す）は、PR で見える形で上の file を直す。

## release に付ける CLI に入る物

CLI（`artifact-shelf`。macOS の arm64 用）も外に出す物なので、image と同じに、入ってよい物を決めてある。release の `check-cli` が出す前に、みな確かめる。1 つでも違えば落ちて、出ない。CLI は macOS 用でも、Linux（arm64）の runner で zig と cargo-zigbuild を使って作る（GitHub の macOS の runner は取り合いで、付かずに止まることがあるので使わない）。CI では、job `cli` が PR ごとに `check-cli` と同じ段をみな流す。Linux では macOS の binary を動かせないので、`--version` と動くかは、同じ source から作った Linux の binary で見る。本物の Mac で動かして見る段は無い。

| 見る物 | 決まり | 書いてある所 |
|---|---|---|
| build | home と repo の path を、決まった名に付け替えて作る（Rust は source の path を binary に埋め込むので、そのままだと build した人の home の path が出る）。秘密は渡さない | `ci/build-cli.sh` |
| binary の形 | macOS の arm64 の実行 file（macOS 11.0 から動く。ad-hoc の署名がある）。つながる library は OS の物だけ。`--version` が `Cargo.toml` のバージョンと同じ（同じ source の Linux の binary で打つ。macOS の binary には、そのバージョンの字があることを見る） | `ci/check-cli.sh`・`ci/macho-info.pl`・`ci/cli-libs.txt` |
| binary の中の字 | image の binary と同じ決まり（home の path・mail の形・秘密の鍵や token の頭が無い。gitleaks も掛ける）。同じ script を使う | `ci/scan-binary.sh`・`ci/strings-deny.txt`・`ci/strings-allow.txt` |
| tar の中身 | `artifact-shelf`・`LICENSE`・許しの文（第三者の crate の一覧 `artifact-shelf.third-party.txt`・`rust-std-COPYRIGHT.html`・`third-party-holders.txt`。image と同じ作り方。macOS の binary は musl を入れないので、musl の COPYRIGHT は無い）だけ。持ち主は `root`/`wheel` に固定し、macOS が足す付け足しの file を入れない | `ci/pack-cli.sh`・`ci/cli-contents.txt`・`ci/about-cli.sh` |
| 動くか | 同じ source から作った Linux の binary を、同じ commit の新しい server に向けて打つ（CLI の試験。`ARTIFACT_SHELF_TEST_BIN` にその binary を渡す） | `crates/cli/tests/` |

- `check-cli` は、書き込みの権限も秘密も持たない。`push` は、渡された tar の checksum を見てから、作り直さずに release に付ける。
- CLI は、認証の token も設定の file も持たない。build の時に binary に焼き込む値は、バージョンだけ。
- 署名は linker が付ける ad-hoc の物だけで、公証はしていない。出どころの記録（provenance）も付けない。
