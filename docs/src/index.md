# artifact-shelf

ページ（HTML）と file（画像・PDF・字の file）の置き場のサーバー。置かれたページと file を DB（SQLite）に持ち、番号を付け、API で絞って探せるようにする。artifact-shelf は画面を持たず、一覧の画面は lightboard（castlist・artifact-shelf・message-records・four-keys などの画面をまとめて出すサーバー）が出す。
`roster page`・`roster file` の命令（[roster](https://github.com/uraitakahito/roster)）が、ここの API を呼ぶ。
AI のメンバーどうしのメッセージの記録は、ここには無く、[message-records](https://github.com/uraitakahito/message-records)（前の名 pagetray）が持つ。画面は lightboard が出す。
artifact-shelf は、2026-12 に pagetray 2.1.1 から分けた（AI-59）。この本の「（pagetray 2.1.0 から）」のようなバージョンの注は、分ける前の pagetray のバージョン（[CHANGELOG.md](https://github.com/uraitakahito/artifact-shelf/blob/main/CHANGELOG.md) の「pagetray のバージョン」）。artifact-shelf のバージョンは、「（artifact-shelf 1.1.0 から）」のように名を付けて書く。

```mermaid
flowchart LR
  roster["roster page・roster file<br>（curl）"] -->|"/api/…（restJson1）"| srv
  lightboard["lightboard<br>（画面）"] -->|"/api/…"| srv
  browser["browser"] -->|"ページの本文・file の中身"| srv
  subgraph host["host（127.0.0.1 だけ）"]
    srv["artifact-shelf<br>（container）"] --> db[("SQLite<br>volume artifact-shelf-data-v1")]
  end
```

## この本の章

| 章 | 中身 |
|---|---|
| [動かす](run.md) | 起こす・確かめる・DB のバックアップを取る・バックアップから戻す・止める・バージョンを上げる |
| [CLI](cli.md) | 置き場を端末から操作する命令の入れ方と一覧 |
| [API の仕様](api.md) | 呼ぶ側が頼ってよい形（操作・誤り・守りの層） |
| [release を出す](release.md) | image を出す手順と、image に入ってよい物 |
| [開発](development.md) | source の作り・試験・この本の直し方 |
| [DB の作り](db.md) | 表・列・一意と索引と、表どうしの結び |
| [用語集](glossary.md) | 文書と code で使う語と、使わない言い方 |

## API の早見

呼ぶ側が頼ってよい形は [API の仕様](api.md)。ここは早見。API は Smithy の定義から作り、protocol は restJson1（欄の名は camelCase、誤りは header `X-Amzn-Errortype` と本文の `message`）。

| 道 | 中身 |
|---|---|
| `POST /api/projects/<project>/keys/<key>/kinds/<kind>/pages?role=&workspace=` | ページを置く（`CreatePage`）。本文は HTML。番号を決めて `201` と JSON を返す。`n`・`createdAt` は取り込みの時だけ付け、番号が使われていれば `409` |
| `GET /api/pages` | ページを探す（`ListPages`）。`project`・`key`・`kind`・`role`・`workspace`・`q`・`reply`・`on`・`verdict`・`session`・`sort` で絞る。`maxResults` と `nextToken` でページを送る。`{"pages":[…]}` |
| `PUT /api/projects/<project>/keys/<key>/kinds/<kind>/pages/<n>/reply` | 返事の状態を書く（`SetReplyState`） |
| `POST /api/projects/<project>/keys/<key>/kinds/<kind>/pages/<n>/review` | レビューの印を書く（`AddReviewMarks`） |
| `DELETE /api/pages?project=[&key=][&kind=][&n=]` | 合うページを消し（`DeletePages`）、番号を表 `removed` に残して、消した path の一覧を返す。`n` には `key` と `kind` が要る。人は見分けない（だれが消してよいかは、呼ぶ側が決める） |
| `GET /<project>/<key>/<kind>-<n>.html` | 本文。無ければ `404`、消したページは `410` |
| `POST /api/projects/<project>/keys/<key>/files?name=&role=&workspace=` | file を置く（`CreateFile`）。本文は file の中身（`Content-Type` が要る）。`name` は `<語>.<拡張子>` で、番号を決めて `201` と JSON を返す。受けない種類は `415`、16 MiB を超えれば `413` |
| `GET /api/files` | file を探す（`ListFiles`）。`project`・`key`・`role`・`workspace`・`q`・`session`・`sort` で絞る。`{"files":[…]}` |
| `DELETE /api/files?project=[&key=][&name=][&n=]` | 合う file を消し（`DeleteFiles`）、番号を表 `files_removed` に残して、消した path の一覧を返す。人は見分けない |
| `GET /<project>/<key>/files/<語>-<n>.<拡張子>` | file の中身。無ければ `404`、消した file は `410` |
| `GET /api/events` | 置かれるたび・書かれるたびに 1 件を push（SSE。file は `event: file`、返事は `event: reply`、印は `event: review`） |
| `GET /api/backup` | DB のバックアップ |
| `GET /api/logs` | 残した記録 |
| `GET /healthz` | 生きているかと、サーバーのバージョン（`{"status":"ok","version":"<version>","legacySenderQueries":<数>}`。数は、送り手の古い名で来た要求の数） |

- **同じ host の中からだけ**: `Host` が `127.0.0.1`・`localhost` でない要求と、`Origin` の付いた書く要求は断る（例外は無い。[API の仕様](api.md) の「守りの層」）。
- **誤りの文の言語**: 誤りの `message` は、頼みの `Accept-Language` の言語（`ja` か `en`）で返す（pagetray 2.1.0 から）。言語を付けない頼みには、英語。CLI（`artifact-shelf`）の help と出力は、`--lang` か環境変数 `ARTIFACT_SHELF_LANG` の言語で出て、無ければ環境の言語、それも無ければ英語（[CLI](cli.md) の「言語」）。
- **種類と役割の名**: 一覧は持たない。字の形（英小文字で始まり、英小文字・数字・`-` で 32 字まで）だけを見る。
- **画面**: artifact-shelf は画面を持たない（画面は lightboard が出す）。ページの一覧は lightboard の `http://127.0.0.1:8803/pages/` にあり、前の画面の道（`/`・`/<project>/`・`/<project>/<key>/`・`/messages`）は `404` を返す。
- **番号**: 書く接続は 1 本で、1 つの SQL が「今の最大 ＋ 1」を取って足す。最大は、置いてあるページ（`pages`）と消したページ（`removed`）の両方から取るので、消した番号は 2 度使わない（古い URL が別のページを指さない）。取り込みで消した番号を名指すと `409`。置いたページを書き換えるエンドポイントは無い。file も同じ（表は `files` と `files_removed`）。
- **消す**: 1 つの取引で、`removed` に番号を写し、`pages_fts` と `pages` の行を消す。file は、`files_removed` に番号を写し、`files` の行を消す。本文も file の中身も残さない（戻せない）。
