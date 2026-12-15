# artifact-shelf

AI の担当が置くページ（HTML）と file（画像・PDF・字の file）の置き場のサーバー。置かれたページと file を DB（SQLite）に持ち、番号を付け、API と CLI で絞って探せるようにする。画面は持たない（一覧の画面は callboard が出す）。
この Mac の中（`127.0.0.1`）だけで使う物で、`roster page`・`roster file` の命令（[roster](https://github.com/uraitakahito/roster)）が、ここの API を呼ぶ。

A local-only store for the pages (HTML) and files that AI agents place. It keeps them in SQLite, numbers them, and makes them searchable through its API and CLI. It has no screens; the list screens are served by callboard.

## ドキュメント

動かし方・CLI・API の仕様・release の出し方・開発の手引きは、docs の site にある。

- **日本語** — <https://uraitakahito.github.io/artifact-shelf/>
- **English** — <https://uraitakahito.github.io/artifact-shelf/en/>

よく開く章: [動かす](https://uraitakahito.github.io/artifact-shelf/run.html)・[CLI](https://uraitakahito.github.io/artifact-shelf/cli.html)・[API の仕様](https://uraitakahito.github.io/artifact-shelf/api.html)・[開発](https://uraitakahito.github.io/artifact-shelf/development.html)

site の原文は [`docs/`](docs/)、版ごとに変えたことは [CHANGELOG.md](CHANGELOG.md)。

## License

[MIT](LICENSE)
