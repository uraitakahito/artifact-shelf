# artifact-shelf

AI の担当が置くページ（HTML）と file（画像・PDF・字の file）の置き場のサーバー。置かれたページと file を DB（SQLite）に持ち、番号を付け、API と CLI で絞って探せるようにする。画面は持たない（一覧の画面は callboard が出す）。
この Mac の中（`127.0.0.1`）だけで使う物で、`roster page`・`roster file` の命令（[roster](https://github.com/uraitakahito/roster)）が、ここの API を呼ぶ。

2026-12 に pagetray 2.1.1 から分けた（版は 1.0.0 から）。AI の担当どうしのメッセージの記録は、[pagetray](https://github.com/uraitakahito/pagetray) に残る。ページと file の API の道は、pagetray の時と同じ。

誤りの文は、頼みの `Accept-Language` の言語（日本語か英語）で返す（言語を付けない頼みには英語）。CLI の字は、`--lang` か環境変数 `ARTIFACT_SHELF_LANG`（`ja`・`en`）で選ぶ（無ければ環境の言語、それも無ければ英語）。

A local-only store for the pages (HTML) and files that AI agents place. It keeps them in SQLite, numbers them, and makes them searchable through its API and CLI. It has no screens; the list screens are served by callboard. It was split from pagetray 2.1.1 in 2026-12 (versions restart at 1.0.0); the message records between AI agents stay in [pagetray](https://github.com/uraitakahito/pagetray), and the API paths for pages and files are unchanged.

Error messages are returned in the language of the request's `Accept-Language` header (Japanese or English; English when no language is given). The CLI prints in the language chosen with `--lang` or the `ARTIFACT_SHELF_LANG` environment variable (`ja` or `en`); without them it follows the locale, and falls back to English.

## ドキュメント

使い方・API の仕様・release の出し方・開発の手引きは、docs の site にある。

- **日本語** — <https://uraitakahito.github.io/artifact-shelf/>
- **English** — <https://uraitakahito.github.io/artifact-shelf/en/>

site は [`docs/`](docs/)（mdBook）から作り、release の tag（`v*`）を打った時に GitHub Pages に出す。版ごとに変えたことは [CHANGELOG.md](CHANGELOG.md)。

## 動かす

Apple Container（`container` CLI）で、release の image を動かす。`<version>` は [release](https://github.com/uraitakahito/artifact-shelf/releases) の版。

```sh
container volume create artifact-shelf-data-v1    # 初めての時だけ
container run -d --name artifact-shelf.box \
  -p 127.0.0.1:8801:8080 \
  -p 127.0.0.1:8800:8080 \
  -v artifact-shelf-data-v1:/data \
  -m 200M -c 1 \
  ghcr.io/uraitakahito/artifact-shelf:v<version>
curl -s http://127.0.0.1:8801/healthz    # {"status":"ok","version":"<version>"}
```

`-p` には必ず `127.0.0.1:` を書く（書かないと LAN に開く）。`8800` は前の置き場の port で、前に置いたページの URL を同じ path で開けるように、同じ container が待ち受ける。digest の確かめ・送り手を castlist に聞く設定・確かめる・DB の写しを取る・写しから戻す・止める・版を上げるは、site の「[動かす](https://uraitakahito.github.io/artifact-shelf/run.html)」にある。

## CLI

`artifact-shelf` は、置き場を端末から操作する命令（探す・読む・置く・消す・DB の写し）。release に macOS（arm64）用の binary が付いている。入れ方と命令の一覧は、site の「[CLI](https://uraitakahito.github.io/artifact-shelf/cli.html)」にある。

```sh
gh release download v<version> -R uraitakahito/artifact-shelf -p 'artifact-shelf-v<version>-aarch64-apple-darwin.tar.gz*'
shasum -a 256 -c artifact-shelf-v<version>-aarch64-apple-darwin.tar.gz.sha256
tar -xzf artifact-shelf-v<version>-aarch64-apple-darwin.tar.gz -C ~/.local/bin artifact-shelf
artifact-shelf status
```

## docs を手元で見る

道具の入れ方は、site の「[開発](https://uraitakahito.github.io/artifact-shelf/development.html)」の「この本を直す」にある。

```sh
ci/docs-build.sh
python3 -m http.server -d docs/book    # http://localhost:8000/
```

## License

[MIT](LICENSE)
