# API の仕様

artifact-shelf を呼ぶ側（`roster page`・[CLI](cli.md) の `artifact-shelf` など）が頼ってよい形を書く。API は Smithy の定義（`model/model/artifact-shelf.smithy`。名前空間 `ai.artifactshelf`）から作る。protocol は `aws.protocols#restJson1`。

守るのは、データ（ページと file の行・番号・消した番号）と、そこから決まる振る舞い（番号は 2 度使わない・消したページは 410・本文は置いたままの byte で返す など）と、ページと file の URL の形。ただし、置いて日のたった画像（png・jpg）は、置き場が WebP に縮めて差し替えることがある（2.3.0 から。下の「古い画像を縮める」）。

## 共通の決まり

castlist の API の「[共通の決まり](https://uraitakahito.github.io/castlist/api.html)」と同じ決まりに従う。共通の形（誤り・時刻・ページ送り）は、castlist の定義の `ai.common` を、castlist の release の tag で固めて取る（下の「定義の取り方」）。

| 決まり | 形 |
|---|---|
| 道の頭 | API は `/api/` の下。`/healthz` と、ページと file の本文の URL だけは外 |
| protocol | `aws.protocols#restJson1`。誤りの種類は header `X-Amzn-Errortype` と本文の `message` |
| 欄と引数の名 | camelCase（`createdAt`・`askedAt`・`answeredAt`・`waitsOn`・`sessionIssuer`・`sessionRef`・`maxResults`・`nextToken`） |
| 時刻 | RFC 3339 の UTC（末尾 `Z`。`ai.common#DateTime`）。時差の付いた時刻（`+09:00`）は生成した層が 400 で断る。残す字は UTC・ミリ秒まで・24 字（`2026-11-24T00:00:00.000Z`）にそろえ、字の順が時刻の順になる |
| 誤り | 定義に書いた型だけ: 400 `ValidationException`・404 `NotFound`・409 `Conflict`・410 `Gone`・415 `UnsupportedMediaType`（`ai.artifactshelf` の型。file の種類を受けない。下の「file を置く」）・500 `InternalError`（server の中の失敗。訳は記録に書き、答えは決まった字。`@retryable` は付けない）・503 `Unavailable`（混んでいる・時間切れ・呼ぶ先の castlist が答えない。`@retryable`）。守りの層が断る 403 `Forbidden`・413 `PayloadTooLarge`・503 `Unavailable` は、service の `errors` に置き、どの操作の誤りにも入る。生成した層の外の道（本文・SSE・backup・logs）の誤りも、同じ形で返す。生成した層が自分で返す物は、知らない道の 404 `UnknownOperationException`（本文は `{}`）・読めない引数の 400 `SerializationException`・違う `Content-Type` の 415 `UnsupportedMediaTypeException` |
| 誤りの文の言語 | 誤りの `message` は、頼みの `Accept-Language` の言語で返す（pagetray 2.1.0 から）。言語は日本語（`ja`）と英語（`en`）。並びを前から見て、初めに当たった物を選ぶ（`ja-JP` は `ja`。重み `;q=` と `q=0` は見ない。header の行が 2 つあれば、初めの行だけを見る）。**header が無い・`*`・どちらでもない言語（`fr` など）は、英語**。日本語で受けるには `Accept-Language: ja` を付ける（[CLI](cli.md) と roster と lightboard は、いつも言語を付ける）。誤りの種類（`X-Amzn-Errortype`）と状態の数は、言語で変わらない。守りの層と手の道（ページの本文・file の中身・backup・logs）が断る文も、同じ決まりで返す。生成した層が自分で返す文（定義の形の検査の 400・生成した層が読めない本文・知らない道）は、いつも英語（同じ 400 `SerializationException` でも、守りの層が本文を読み切れない時の文は、頼みの言語）。文は `crates/server/locales/{en,ja}/main.ftl` に在る（足し方は [開発](development.md) の「外に出す文」） |
| id | 道に入る id は字にする。ページの番号 `n` も、頭に 0 の無い数の字（`"7"`。`^[1-9][0-9]{0,17}$`）で、答えの `n` も字 |
| ページ送り | `@paginated`。`maxResults`（1〜1000。既定 100）と、前の答えの `nextToken` をそのまま渡す |
| 状態の数 | `@http` の `code`（置けば 201） |
| 決まった字の欄 | `waitsOn`・`verdict`・`reply` などは、enum でなく `@pattern` の字で書く（castlist と同じ訳: codegen-server 0.1.40 の作る protocol の試験が、要る enum を空の字から作って落ちる） |
| 知らない欄と引数 | restJson1 は読み飛ばす。重ねられない引数を 2 度付ければ初めの物を使う |
| バージョン | バージョンの header とバージョンだけを返す道は無い。形のバージョンは、service のバージョン（`GET /healthz` の `version`）と、定義の release の tag との `smithy diff`（`ci/gen.sh --diff`。壊す変わりで落ちる）で守る |

呼ぶ側は、知らない欄を読み飛ばし、`message` の文で分けないこと（誤りは状態の数と `X-Amzn-Errortype` で見分ける。`message` の字は、頼みの言語とバージョンで変わる: 上の表の「誤りの文の言語」）。

## 操作

| 操作 | 道 |
|---|---|
| `GetHealth` | `GET /healthz`（`{"status":"ok","version":…,"legacySenderQueries":…}`。`legacySenderQueries` は、起きてから送り手の古い名で来た要求の数。下の「送り手の古い名」） |
| `CreatePage` | `POST /api/projects/{project}/keys/{key}/kinds/{kind}/pages`（本文は HTML。引数 `role`・`workspace`・`n`・`createdAt`・`sessionIssuer`・`sessionRef`） |
| `ListPages` | `GET /api/pages`（引数 `project`・`key`・`kind`・`role`・`workspace`・`q`・`reply`・`on`・`verdict`・`session`・`sort`・`maxResults`・`nextToken`） |
| `SetReplyState` | `PUT /api/projects/{project}/keys/{key}/kinds/{kind}/pages/{n}/reply`（本文 `{"state":…,"on":…}`） |
| `AddReviewMarks` | `POST /api/projects/{project}/keys/{key}/kinds/{kind}/pages/{n}/review`（本文 `{"verdict":…,"targets":[…]}`） |
| `DeletePages` | `DELETE /api/pages?project&key&kind&n` |
| `CreateFile` | `POST /api/projects/{project}/keys/{key}/files`（本文は file の中身。`Content-Type` が要る。引数 `name`・`role`・`workspace`・`n`・`createdAt`・`sessionIssuer`・`sessionRef`・`shrunk`・`originalSize`・`originalSha256`・`originalType`） |
| `ListFiles` | `GET /api/files`（引数 `project`・`key`・`role`・`workspace`・`q`・`session`・`sort`・`maxResults`・`nextToken`） |
| `DeleteFiles` | `DELETE /api/files?project&key&name&n` |
| `GetPageFacets` | `GET /api/pages/facets`（引数なし。pagetray 1.3.0 から） |
| `ListReviews` | `GET /api/reviews`（引数 `target`。pagetray 1.3.0 から） |
| `GetFileRules` | `GET /api/files/rules`（引数なし。pagetray 1.3.0 から） |
| `GetShrinkStatus` | `GET /api/shrink`（引数なし。2.3.0 から。下の「古い画像を縮める」） |

手の道（Smithy の外）: ページの本文 `GET /{project}/{key}/{kind}-{n}.html`・file の中身 `GET /{project}/{key}/files/{語}-{n}.{拡張子}`・新着の知らせ `GET /api/events`（SSE）・`GET /api/backup`・`GET /api/logs`。画面の道は無い（pagetray 2.0.0 で外した。下の「画面」）。

- 置かれたページの URL は切らない。だから本文の URL は Smithy の外の手の道にする（`.html` の付いた 1 段は、Smithy の道の label にできない）。
- `/api/` の下の道は、みな生成した層か、名指した手の道に行く。本文の道（`/{project}/{key}/{file}`）は `/api/…` を受けない（`project` に `api` は置けない）。
- `GET /api/backup`（`crates/server/src/hand.rs`）: DB の隣の一時の file（`<DB>.backup-<pid>-<番号>`）に `VACUUM INTO` で揃ったバックアップを作り、開いてから名を消し（作る・開く・名を消すは別の task でするので、バックアップを作る間に時間切れで 503 を返しても、client が切っても、一時の file は残らない。止める合図で、バックアップを作る途中に process が終わった時だけは残り得る）、`application/vnd.sqlite3`（`Content-Disposition: attachment; filename="pages.db"`）で読みながら送る。読む接続で作る（バックアップを作る間、書く物を待たせない）。誤りは restJson1 の形の 403 `Forbidden`（下の 1 つ目）・503 `Unavailable`・500 `InternalError`。時間切れは答えの頭まで（バックアップを作る間）を数え、送る間は数えない（下の「守りの層」）。この道の時間切れは、ほかの道の 5 秒でなく 120 秒（`BACKUP_TIMEOUT`。2.2.2 から。前は 5 秒で、776 MB の DB を写すのに 5 秒を越えて 503 になった。t-qka5）で、バックアップを作るのに 120 秒を過ぎれば 503 `Unavailable`。
  - browser の中のページからの要求（`Origin` が付いた、か `Sec-Fetch-Site` が `none` でない値で付いた）は、バックアップを作る前に 403 `Forbidden` で断る（2.2.1 から。t-qka5。`same-origin`・`same-site` と知らない値も断るのは 2.2.3 から。t-w33t）。GET でも DB をまるごと写す重い仕事なので、ほかの site のページや、127.0.0.1 の別の口・同じ口のページに `<img src="http://127.0.0.1:8801/api/backup">` を繰り返し読ませて、CPU と volume の書き込みを使わせない（中身はそのページから読めない）。browser はページから出した要求に `Sec-Fetch-Site` を必ず付け、ページはそれを替えられない。守りの層は `GET`・`HEAD` の `Origin` を通すので、この道が自分で見る。`curl`・roster・CLI は、どちらの header も付けない（今どおり返す）。browser から取れるのは、人が URL を打った時（`Sec-Fetch-Site: none`）だけ。
  - `HEAD` には、バックアップを作らずに header（`Content-Type`・`Content-Disposition`）だけを返す（2.2.1 から。前は GET と同じに作ってから本文を捨てていた）。
- `GET /api/logs`: `text/plain; charset=utf-8` で、終わり方の印と、古い順の記録（中身の形は [動かす](run.md) の「落ちた後に調べる」。行の形は仕様に入らない）。記録の置き場が無い時（Router を直に呼ぶ試験）は 404（形は restJson1 の `NotFound`）。

## ページを置く（CreatePage）

| 欄・引数 | 決まり |
|---|---|
| `project`・`key`（道） | 英数字と `.` `_` `-` で 1〜255 字。`.` と `..` は 400（server）。`project` に `api` は 400（server） |
| `kind`（道）・`role`（引数。要る） | 英小文字で始まり、英小文字・数字・`-` で 1〜32 字。名の一覧は server が持たない（呼ぶ側が決める） |
| `workspace` | 英数字と `:` `.` `_` `-` で 0〜64 字。無ければ空 |
| `n` | 取り込みの時だけ。数の字（`0`・`01`・`abc` は 400） |
| `createdAt` | 取り込みの時だけ。UTC の RFC 3339。ミリ秒より細かい時刻は 400（切って残すと、取り込んだ時刻が替わる）。0001 年から 9999 年まで（0000 年は答えの時刻に書けないので、生成した層が 400） |
| `sessionIssuer`・`sessionRef` | 送り手の付随する id。両方書くか、両方書かない（片方だけは 400）。`sessionIssuer` は英小文字・数字・`-`・`.` で 1〜64 字、`sessionRef` の形は `ai.common#SessionRef`（castlist と同じ。`種類:値` で、値は制御字の無い 1〜256 字。空白や `/` も通る）。castlist に聞く所は下の「送り手」。古い名 `actorIssuer`・`actorRef` は 400（下の「送り手の古い名」） |
| 本文 | `Content-Type: text/html`（`; charset=…` は付いてよい）。ほかの種類と、`Content-Type` の無い要求は、生成した層が 415 `UnsupportedMediaTypeException`。空の本文は、生成した層が 400 `ValidationException` で断る（欄の path は `/body`）。UTF-8 でなくても受ける（題と検索の字は、読めない byte を置き換えて取る） |

- 番号: 書かなければ、同じ `project`・`key`・`kind` の置いた番号と消した番号の最大 + 1（初めは 1）。書く接続は 1 本なので、並べて置いても重ならず抜けない。書けばその番号で置き、置いた番号・消した番号なら 409 `Conflict`（何も替えない）。次に任せた番号は、取り込んだ番号の次になる。
- 答えは 201 で、ページの記録（本文は入らない）と、要求の `Host` で組んだ `url`（header `Location` にも）。置いた時は、返事・判定・見た物の欄は無い。送り手の欄（`sender`）は、付随する id を書いた時だけ。
- 検査の順: 引数の形（400）→ 送り手の古い名（400）→ 付随する id の組（400）→ castlist（400・503）→ DB（409・503）。前で断れば、後は見ない（castlist に聞かない・何も残さない）。
- 題は大小を問わない初めの `<title>` の中身（文字参照を戻し、空白を 1 つにまとめる。無ければ空）。検索の索引には、題と、tag・script・style・comment を除いて文字参照を 1 度戻した字を入れる（`crates/server/src/text.rs`）。
- 混んでいて書く接続を 2 秒（`WRITE_WAIT`）待っても取れなければ 503 `Unavailable`（問い合わせの時間切れ 5 秒より前に答える）。
- 本文は 16 MiB まで（超えれば、守りの層が 413 `PayloadTooLarge`。下の「守りの層」）。

## 送り手

付随する id（`sessionIssuer`・`sessionRef`）を書いて置けば、[castlist](glossary.md)（セッションの本当の id と名を持つ、artifact-shelf を動かす環境の別の container のサーバー）に送り手を聞き、答えと一緒に残す。後から castlist の答えが変わっても、残した物は変えない。

- castlist の居場所は `ARTIFACT_SHELF_CASTLIST_URL`（聞く先）。`http://<host>:<port>` の形だけ（後ろの `/` はよい。path・利用者の名・`https://`・port の無い物・port 0 は、起きる前に断る）。空か無ければ castlist は無い。起こす binary（`artifact-shelf-server`。下の「起こし方」）が、DB を開く前に `Castlist::from_env` で見て、形が違えば止まる。画面の link の頭 `ARTIFACT_SHELF_CASTLIST_LINK_URL` は読まない（画面と一緒に無くした。書いてあっても、形の違う値でも起きる）。
- 聞くのは `ResolveSessions`（`POST /api/sessions/resolve`、本文 `{"issuer":…,"refs":[…]}`）を 1 度。castlist の定義から作った client（`crates/castlist-client/`）で呼ぶ。書く取引を始める前に聞く（castlist を待つ間、書く接続を握らない）。
- HTTP の client は、`aws-smithy-http-client` の hyper の作りの、TLS の無い HTTP/1.1（`Builder::new().build_http()`。features は `default-client` だけ。`default-client` は証明書を読む crate（`rustls-native-certs`・`rustls-pki-types`）を引くが、TLS の実装（rustls・aws-lc・ring・s2n）は入らない）。接続は使い回さない（`pool_max_idle_per_host(0)`。1 度ごとにつなぐので、castlist が閉じた古い接続で落ちることがない）。
- 待つのは 1 度に 1 秒（つなぐ・送る・答えを読み終えるまでの全部。client の `operation_timeout`）。送り直さない（`RetryConfig::disabled()`。castlist の `Unavailable` は `@retryable` だが、送り直すかは artifact-shelf の呼び手が決める）。
- castlist は `Host` が 127.0.0.1・localhost でない要求と、`Origin` の付いた書く要求を断るので、つなぐ先がどこでも `Host: 127.0.0.1` で送り、`Origin` は付けない。
- 答えの見方: 聞いた `ref` の答えが無い・`asOf` が無い（生成した client は、答えに無い `@required` の欄を既定の値で埋めるので、1970 年の初めの時刻は無い物とする）・セッションの `id` が `ai.common#SessionId` の形でない（答えに入れて返す）・`kind` が `ai`・`human` でない・`name` が 1〜128 字でないか制御字を持つ、のどれかなら読めない答えとする。答えの大きさの上限は持たず、1 秒の時間切れに任せる。

| castlist の答え | artifact-shelf の答え | 残す物 |
|---|---|---|
| 送り手を知っている | 201。`sender` に `issuer`・`ref`・`session`（`id`・`name`・`kind`）・`resolvedAt`（答えの `asOf`） | ページと、送り手の行（答えた時刻は残す字の 24 字） |
| 送り手を知らない（`session` が無い） | 400 `ValidationException`（`message` は、日本語なら「castlist に登録の無い送り手（…）」。`fieldList` の path は `/sessionRef`） | 何も残さない |
| つながらない・1 秒で答えない・2xx でない・読めない | 503 `Unavailable`（`message` は、聞けない訳ごとの 1 文で、頼みの言語。日本語なら「castlist に聞けない（訳）。…」。訳は記録にも書く。記録の訳は、頼みの言語に依らない決まった英語の字（`castlist: cannot connect ref=…` の形。訳は `no answer within 1 second`・`cannot connect`・`castlist returned <status>`・`cannot read the answer`・`the answer has an unexpected shape`・`the answer lacks the sender that was asked for` の 6 つ）で、答えと同じ粗さ。つなぎの誤りの細かい字（hyper の誤り）は、答えにも記録にも書かない） | 何も残さない |
| castlist が無い（`ARTIFACT_SHELF_CASTLIST_URL` が空） | 201。`sender` は `issuer`・`ref` だけ | ページと、答えの欄の空の送り手の行 |

呼び手は、`fieldList` に `/sessionRef` のある 400 を「castlist に登録が無い送り手（session が castlist に登録されてから打ち直す）」と見分ける。503 は、少し待ってから送り直す。

- 知らない送り手を 400 にするのは、castlist の `PutEvent` が、引けない `by` を 400 `ValidationException` にするのと同じにするため（誤りの型を増やさない）。
- 送り手の行は足すだけ（trigger が書き換えと消すのを断る）で、置くたびに 1 行（同じ送り手でもまとめない）。ページと同じ取引で足すので、番号が使われていて 409 なら、送り手の行も残らない。
- `sender` は `ai.artifactshelf#Sender`（`ref` は castlist と同じ `ai.common#SessionRef`、`session` は `ai.common#SessionSummary`）。server の骨は、答えにだけ使う形の決まり（`SessionSummary` の `id`・`kind` の `@pattern`）にも使わない検査の関数を作るので、`ci/gen.sh` が骨の `lib.rs` の頭に `#![allow(dead_code)]` を足す。

## 送り手の古い名

1.1.0 で、送り手の名を「アクター」から「セッション」に替えた（castlist 4.1.0・pagetray 3.1.0 と同じ。t-2gjz）。1.1.0 は古い名と新しい名の両方を受けた。2.0.0 は古い名を断る（pagetray 4.0.0 と同じ）。

| 古い名 | 新しい名 | 1.1.0 | 2.0.0 |
|---|---|---|---|
| 引数 `actorIssuer`・`actorRef`（`CreatePage`・`CreateFile`） | `sessionIssuer`・`sessionRef` | 両方受けた | 古い名が 1 つでもあれば（新しい名と同じ値でも）400 `ValidationException`（下） |
| 引数 `actor`（`ListPages`・`ListFiles`） | `session` | 両方受けた | あれば（`session` と並べても、同じ値でも）400 `ValidationException`（下） |
| 答えと新着の知らせの `sender.actor` | `sender.session` | 両方載せた（同じ物）。CLI の出力（`--json`）も同じ | `session` だけ。CLI の出力も同じ |
| DB の列 `senders.actor_*`・索引 `senders_actor` | `session_*`・`senders_session` | 替えない | 移行 `0004_rename_session.sql` で替える（[DB](db.md) の `senders`） |

- 古い名の断り: 何も置かず、castlist にも聞かない。`message` は、日本語なら「古い名 actorIssuer・actorRef は、2.0.0 から受けない。sessionIssuer と sessionRef を使う」。`fieldList` の path は古い名（`actorRef` があれば `/actorRef`、無ければ `/actorIssuer`）。一覧の絞りの `actor` は、`message` が「古い名 actor は、2.0.0 から受けない。session を使う」、`fieldList` の path は `/actor`（黙って読み捨てると、古い呼び手が絞れたと思ってみなの行を読むので断る。castlist 5.0.0 と同じ）。
- 断った要求は、`logs/server.log` に `legacy-sender-query` の warn の行を 1 行書き（`operation=<CreatePage・CreateFile・ListPages・ListFiles> issuer=<送り手の issuer か ->`。一覧の絞りは `-`。ref と id の値は書かない）、`/healthz` の `legacySenderQueries` を 1 足す（起きてからの数。server.log は回るので、数は `/healthz` で見る）。呼ぶ側に古い名が残っていないかを、この数で見る。
- 定義（`model/model/artifact-shelf.smithy`）には、断るために古い名の引数（置く要求の `actorIssuer`・`actorRef`、一覧の絞りの `actor`）を `@deprecated` のまま残した（形を持たないと、生成した層が知らない引数として読み捨てる）。

## ページの記録

`ListPages` の行と、`SetReplyState`・`AddReviewMarks` の答えは、同じページの記録（`ai.artifactshelf#Page`。本文と `url` は入らない）。`CreatePage` の答えの欄（`url`・`Location` のほか）に、返事と印の欄（`PageState`）を足した物。

- `askedAt`（返事待ちにした時刻）・`answeredAt`（答えた時刻）・`waitsOn`（`review`・`tpm`）・`verdict`・`targets`（書いた順）・`sender` は、値のある時だけ。HUMAN を待つページに `waitsOn` は無い（DB でも空）。
- 送り手は、castlist の答えがあれば `session` と `resolvedAt` も。castlist の無い artifact-shelf が置いたページは `issuer`・`ref` だけ。
- `path` は、この server の中の path（`/<project>/<key>/<kind>-<n>.html`）。`<server の URL><path>` で本文が開く。

## 探す（ListPages）

| 引数 | 決まり |
|---|---|
| `project`・`key`・`kind`・`role`・`workspace` | 同じ値の物。形は置く時と同じ（違えば 400）。`workspace=`（空）も条件で、workspace を書かずに置いたページに当たる |
| `q` | 前後の空白を落とし、空なら絞らない。どの語も 3 字以上なら、語ごとに引用符で囲んだ trigram の全文検索（どの語も含む物。大小を問わない。`"`・`*`・`AND` などはただの字）。3 字に満たない語があれば、`q` 全体を題と本文の字で探す（`instr`。大小を分ける） |
| `reply`・`on` | `reply` は `waiting`（求めて、まだ答えていない）か `answered`（答えた）。`on` はその待ちの相手（`pm`・`ceo`・`review`・`tpm`。既定 `pm`。`ceo` は 2.2.0 から受ける `pm` の新しい名で、同じ相手）。`reply` の無い `on` は 400 |
| `verdict` | `approve`・`concerns`・`reject`・`not-assessed` |
| `session` | 送り手の castlist のセッションの id（`ai.common#SessionId` の形）。castlist の答えの無い送り手のページには当たらない。古い名 `actor` は 400（上の「送り手の古い名」） |
| `sort` | `-createdAt`（新しい順。既定）か `createdAt`（古い順）。同じ時刻は置いた順（新しい順なら、後に置いた物が先） |
| `maxResults`・`nextToken` | 1 ページは既定 100。1〜1000 の外は、生成した層が 400 |

- ページは keyset で続ける: `nextToken` は、検索の種類（`pages`）・`sort`・前のページの最後の行の `createdAt`（残す字）と id を繋いで 16 進にした物（castlist のページの印と同じ形）。同じ時刻の行がページの境に並んでも、抜けず重ならない。辿る間に置いたページ（前のページより新しい）は、新しい順の続きに出ない。
- `nextToken` は同じ `sort` の答えの物を渡す。崩れた物・ほかの検索の物・`sort` の違う物は 400 `ValidationException`（`message` に `nextToken`）。ほかの条件は印に結ばない（castlist の `ListSessions` と同じ）。
- 続きは `nextToken` だけ（時刻の字で切る引数は無い）。
- 読む接続の 1 つの取引で、1 ページより 1 つ多く読み、次のページがあるかを決める。読む接続を 3 秒（`READ_WAIT`）待っても取れなければ 503 `Unavailable`、DB の誤りは 500 `InternalError`。
- SQL は、書いた条件の欠片だけを繋ぐ（`crates/server/src/search.rs`。値は bind する）。`explain query plan` の試験（`crates/server/tests/list.rs`）が、pages を索引なしに端から読まないこと、project・key・送り手・返事待ち・`nextToken` の条件は索引で引くこと、条件の無い一覧と `nextToken` は時刻の索引の順に読む（並べ替えの一時の表を作らない）ことを見る。返事待ちは、返事待ちだけの部分の索引（`pages_waiting`）から引く（条件をじかに書くと、planner は時刻の索引の順に端から読む方を選ぶ）。短い語の検索は、索引の表を端から見る。

## 絞り込みの候補と待ちの数（GetPageFacets）

lightboard のページの一覧の画面が、絞り込みと待ちの数に使う数（pagetray 1.3.0 から）。`GET /api/pages/facets` に引数は無く、どの数も**置き場の全部を数える**（絞らない）。件数が 0 の値は出さない。

| 欄 | 中身 |
|---|---|
| `waiting`・`answered` | HUMAN の返事待ち・答えたページの数 |
| `reviewWaiting` | レビュー待ちのページ（レビューの依頼書）の数 |
| `escalated` | TPM メンバーに上げて、まだ決まっていないページ（レビューのページ）の数 |
| `senders` | 送り手ごとの数。castlist の答えのある送り手だけ。`value` はセッションの id、`note` はその名。新しくページを置いた順に 100 まで（2.1.0 から。前は多い順） |
| `roles`・`kinds`・`projects`・`verdicts` | 役割・種類・project・レビューの判定ごとの数。件数の多い順（同じなら名の順） |
| `workspaces` | workspace の ID ごとの数（書かずに置いた物は空の値）。新しく置かれた順に 100 まで。`note` は、その ID で置かれた Key（`, ` で繋ぐ） |
| `keys` | Key ごとの数。新しく置かれた順に 100 まで |

- 並びの 1 つは `{"value":…,"count":…}` で、添える字のある並び（`senders`・`workspaces`）だけ `note` が付く（無ければ欄ごと無い）。
- どの数も、読む接続の 1 つの取引で読む（同じ時点の数）。`ListPages` の答えとは別の時点。
- 誤りは `ListPages` と同じ（引数の誤りは無い）。

## ページを見たレビュー（ListReviews）

名指したページを見たレビューのページ（種類が `review` で、見た物にその path を書いた物）を返す（pagetray 1.3.0 から）。lightboard のページの一覧の画面が、行の下に「レビュー」の link と判定を出すのに使う。

- 引数 `target` に、見られたページの path（`/<project>/<key>/<kind>-<n>.html`）を並べる（`?target=…&target=…`）。1 つから 200 まで。無い・超える物は 400 `ValidationException`。path の形は見ない（置き場に無い path には、何も返さない）。
- 答えの `reviews` の 1 つは `{"target":…,"path":…,"verdict":…}`: 見られたページの path・レビューのページの path・判定（書いていなければ欄ごと無い）。レビューのページの古い順。1 つのレビューが見た物どうしの順は決めない。
- 読む接続・誤りは `ListPages` と同じ。

## 返事（SetReplyState）

ページ 1 枚の返事の状態を書く。`roster ask human` が返事待ちにし、`roster answer` が答えたにする。lightboard のページの一覧の画面は、この状態で印と件数を出す。本文は JSON の `{"state":"waiting"|"answered","on":"pm"|"ceo"|"review"|"tpm"}`（`on` は無ければ `pm`。`ceo` は 2.2.0 から受ける `pm` の新しい名で、同じ相手。DB には同じ空で書き、答えに `waitsOn` は無い）。答えは 200 で、書いた後のページの記録。

| 今のページ | `waiting`（`on` の相手） | `answered`（`on` の相手） |
|---|---|---|
| 返事を求めていない | 求めた時刻を今にし、待ちの相手を `on` に | `pm`（`ceo`）なら、求めた時刻と答えた時刻に同じ今を入れる。ほかの相手は 409 |
| `on` の相手を待っている | 何も替えない（時刻は初めの物） | 答えた時刻を今に（待ちの相手は替えない） |
| ほかの相手を待っている | 409（待ちを黙って移さない） | 409 |
| 答えた（相手が `on`） | 求めた時刻を今にし、答えた時刻を消す | 何も替えない（答えた時刻を保つ） |
| 答えた（相手が `on` でない） | 求めた時刻を今にし、答えた時刻を消し、待ちの相手を `on` に（求め直しは相手を替えてよい） | 409 |

- 409 `Conflict` は何も替えない（`message` は、日本語なら「そのページは、on の相手の返事を待っていない（何も替えていない）」）。
- 無いページも、消したページも 404 `NotFound`（410 でない）。`project`・`key` の `.`・`..` は 400。`state` の無い本文・JSON でない本文は 400。
- 見る・書く・答えの記録を読むは、書く接続の 1 つの取引。書く接続を 2 秒待っても取れなければ 503、DB の誤りは 500（どちらも何も替えない）。時刻は残す字（24 字）。
- だれが書いてよいかは、呼ぶ側（roster）が持つ。browser の中のページからは書けない（守りの層が `Origin` の付いた要求を 403）。

## レビューの印（AddReviewMarks）

ページ 1 枚に、判定と見た物を書く（`roster ask review`・`roster report review` が書く）。本文は JSON の `{"verdict":…,"targets":[…]}`（どちらも書かなくてよく、本文が無くてもよい。何も書かなければ、何も替えずに記録を返す）。答えは 200 で、書いた後のページの記録。

- `verdict` は、書けば替わり、書かなければ前のまま（消す道は無い）。種類が `review` のページだけ（ほかは 400）。
- `targets` は、置き場のページの path（`/<project>/<key>/<kind>-<n>.html`。本文の道と同じ形）か、空白と制御字の無い `https://…`（2048 字まで。byte でなく字で数える）。1 度に 100 個まで。足すだけで、同じ物は 1 つ（1 度の要求の中で重ねても）、書いた順。足すとページ 1 枚で 100 個を超えるなら 400（判定も替えない）。
- 無いページも、消したページも 404。ページを消すと、見た物も消える（外のキーの `on delete cascade`）。
- 本文の知らない欄は読み飛ばす（上の「共通の決まり」の restJson1）。形の違う本文（`targets` が並びでない など）は、生成した層が 400 `SerializationException`。
- 書く接続・誤り・`Origin` は返事と同じ。

## 消す（DeletePages）

`DELETE /api/pages?project=…[&key=…][&kind=…[&n=…]]`。合うページをみな消す（戻せない）。答えは 200 の `{"removed":[path…]}`（置いた順。合う物が無ければ空）。

- `project` は要る（`.`・`..` は 400）。`key`・`kind`・`n` は、書けば絞る。`kind` だけでもよい（project の中の、その種類をみな）。`n` には `key` と `kind` が要る（無ければ 400「n を書くときは key と kind も書く」）。
- 消したページの番号は、消した時刻（残す字）と `removed` に残し、2 度使わない（本文の URL は 410）。全文の索引の行も消える。見た物（`page_targets`）は外のキーで一緒に消える。送り手の行は残る（足すだけの表）。
- 1 つの取引で、番号を残す・索引の行を消す・ページを消す。書く接続を 2 秒待っても取れなければ 503、DB の誤りは 500（どちらも何も消さない）。
- だれが消してよいかは見ない（呼ぶ側が決める）。browser の中のページからは消せない（守りの層が `Origin` の付いた要求を 403）。

## file を置く（CreateFile）

ページから参照する file（画面の絵・PDF・字の file）を 1 つ置く。本文は中身をそのまま。答えは 201 で、file の記録（中身は入らない）と、要求の `Host` で組んだ `url`（header `Location` にも）。

| 欄・引数 | 決まり |
|---|---|
| `project`・`key`（道） | ページと同じ（`.`・`..`・`project` の `api` は 400） |
| `name`（引数。要る） | `<語>.<拡張子>`。語は英小文字か数字で始まり、英小文字・数字・`-`・`_` で 1〜64 字。拡張子は英数字で 1〜16 字。`.` は 1 つ（形の違いは、生成した層が 400） |
| `role` | ページと同じ形。要る（無ければ server が 400「role が要る」。定義では `@required` にしていない） |
| `workspace`・`n`・`createdAt`・`sessionIssuer`・`sessionRef` | ページと同じ（番号は語と拡張子ごと） |
| `Content-Type`（header。要る） | 拡張子の種類と同じ物（`;` の前を、大小を問わずに比べる。`; charset=…` などは問わない）。無ければ、生成した層が 400 `ValidationException`（欄の path は `/contentType`） |
| 本文 | file の中身（空は、生成した層が 400。欄の path は `/body`）。16 MiB まで |
| `shrunk`・`originalSize`・`originalSha256`・`originalType` | 取り込みの時だけ（2.3.0 から）: 置き場が縮めた file を、縮めた物のまま置く（下の「縮めた物を置く」）。`originalSize` は 1 以上、`originalSha256` は 16 進の小文字 64 字、`originalType` は `image/png` か `image/jpeg`（形の違いは、生成した層が 400） |

### 受ける file の種類

`crates/server/src/files.rs` の `FILE_TYPES`。表に無い種類（動画・HTML・SVG など）は受けない。

| 拡張子 | 返す時の `Content-Type` | 中身の見方 |
|---|---|---|
| `png` | `image/png` | 頭が PNG の印 |
| `jpg`・`jpeg` | `image/jpeg` | 頭が `FF D8 FF` |
| `gif` | `image/gif` | 頭が `GIF87a` か `GIF89a` |
| `webp` | `image/webp` | 頭が `RIFF` で、8〜11 byte 目が `WEBP` |
| `pdf` | `application/pdf` | 頭が `%PDF-` |
| `txt`・`log` | `text/plain; charset=utf-8` | UTF-8 で読めて、NUL が無い |
| `md` | `text/markdown; charset=utf-8` | 同上 |
| `csv` | `text/csv; charset=utf-8` | 同上 |
| `json` | `application/json; charset=utf-8` | 同上 |

- 表に無い拡張子（大文字の `PNG` も）・拡張子と合わない `Content-Type`・頭が拡張子の形でない中身は、415 `UnsupportedMediaType`（`message` に訳。受ける拡張子の一覧・`.png の Content-Type は image/png`・`中身が .png の形でない`）。返す時の `Content-Type` は、送った header でなく表の値。
- 番号: 書かなければ、同じ `project`・`key`・語・拡張子の置いた番号と消した番号の最大 + 1（初めは 1。`screen.png` を置くと `screen-1.png`、もう 1 度置くと `screen-2.png`。前の物は残る）。書けばその番号で置き、置いた番号・消した番号なら 409 `Conflict`（何も替えない）。ページの番号とは別に数える。
- `sha256` は中身の SHA-256（16 進の小文字）、`size` は byte の数、`type` は表の `Content-Type`。
- 検査の順: 引数の形（400）→ 引数の決まりと付随する id の組（400）→ 種類・`Content-Type`・中身（415）→ castlist（400・503）→ DB（409・503）。castlist には、ほかの検査を見終えてから聞く。送り手の残し方は、ページと同じ（上の「送り手」）。
- browser の中のページからは置けない（守りの層が `Origin` の付いた要求を 403。pagetray 2.0.0 で、画面の form から上げる例外を無くした）。画面（lightboard）は、HUMAN から受けた file を、`Origin` を付けずに `role=product-manager` で置く。
- 置いた後に、新着の知らせを送る（下の「新着の知らせ」）。ページか file を置いた後には、縮めの番も起こす（下の「古い画像を縮める」）。

### 縮めた物を置く

置き場が縮めた file（名は `.png`・`.jpg`・`.jpeg` のまま、中身は WebP）を、別の置き場や DB を戻した後の置き場に、縮めた物のまま入れ直すための形（2.3.0 から。`roster file import` が使う）。

- `shrunk=true` の時は、拡張子の種類の代わりに、名が `png`・`jpg`・`jpeg` で、`Content-Type` が `image/webp`、中身の頭が WebP の物だけを受ける（ほかは 415 `UnsupportedMediaType`）。返す時の `Content-Type` は `image/webp`。
- 置いた file には縮めた印（`shrunkAt` は置いた時刻）と、書いた元の値（`originalSize`・`originalSha256`・`originalType`。分かる物だけ）が付き、二度と縮めない。
- `shrunk` を付けずに元の値だけを書くと 400（「originalSize・originalSha256・originalType は shrunk=true の時だけ書く」）。`shrunk` を付けない WebP の中身は、今までどおり拡張子の種類で見る（`.png` の名なら 415）。

決め:

- 本文の種類: 中身は `@httpPayload` の `blob`（`@mediaType` を付けない）にし、要求の `Content-Type` を `@httpHeader("Content-Type")` の欄 `contentType` に結ぶ。`Content-Type` を欄に結ぶと、smithy-rs の server は `Content-Type` を決まった値（`@mediaType` の無い blob なら `application/octet-stream`）と比べる検査を作らないので、どの種類でも handler まで届き、種類の決まりは handler が見る（S3 の `PutObject` と同じ形）。
- 415 の型: 生成した層の `UnsupportedMediaTypeException`（操作の決めた `Content-Type` でない要求。ページの本文が `text/html` でない時など）とは別に、`ai.artifactshelf#UnsupportedMediaType`（`@httpError(415)`）を CreateFile の誤りに置く。呼び手は header `X-Amzn-Errortype` で見分ける（`ai.common` には足さない。file の種類は artifact-shelf だけの決まり）。

## file を探す（ListFiles）

| 引数 | 決まり |
|---|---|
| `project`・`key`・`role`・`workspace` | 同じ値の物。形は置く時と同じ（違えば 400）。`workspace=`（空）も条件 |
| `q` | 前後の空白を落とし、空なら絞らない。名（`<語>.<拡張子>`）に、小文字にした `q` を含む物 |
| `session` | 送り手の castlist のセッションの id。castlist の答えの無い送り手の file には当たらない。古い名 `actor` は 400 |
| `sort`・`maxResults`・`nextToken` | `ListPages` と同じ（keyset。印の頭は `files` で、ページの検索の印は 400） |

- 行は file の記録（`ai.artifactshelf#File`。中身と `url` は入らない）。送り手の欄は、付随する id を書いて置いた時だけ。置いた答えと一覧の行は、`url` のほかは同じ欄・同じ値。
- 置き場が縮めた file（2.3.0 から）は、`shrunkAt`（縮めた時刻）と、分かる物だけ `originalSize`・`originalSha256`・`originalType`（縮める前の値）が付き、`type`・`size`・`sha256` は縮めた物（`type` は `image/webp`）。名・拡張子・番号・`path` は替わらない。縮めていない file には、この 4 つの欄が無い。
- `path` は、この server の中の path（`/<project>/<key>/files/<語>-<n>.<拡張子>`）。ページの URL（3 段）と違い 4 段で、3 段目が `files` なので、ぶつからない。ページからは、相対の path で参照する（同じ Key なら `files/screen-1.png`、別の Key なら `../K-2/files/screen-1.png`）。
- 読む接続・誤りは `ListPages` と同じ。`explain query plan` の試験（`crates/server/tests/files.rs`）が、files を索引なしに端から読まないこと、project・key・送り手・`nextToken` の条件は索引で引くこと、条件の無い一覧と `nextToken` は時刻の索引（`files_created`）の順に読むことを見る。

## 受ける file の種類（GetFileRules）

`GET /api/files/rules` は、受ける file の種類と、1 つの大きさの上限を返す（pagetray 1.3.0 から）。lightboard のページの一覧の画面が、file を受ける前に見る。

- `types`: `{"ext":…,"type":…}` の並び。拡張子（`.` は付けない）と、その file を返す時の `Content-Type`。上の「受ける file の種類」の表と同じ物で、並びは、置き場が種類を断る時の文と同じ。
- `maxBytes`: file 1 つの大きさの上限（byte。16 MiB）。
- DB は読まない。誤りは、守りの層の物だけ。

## 古い画像を縮める（GetShrinkStatus）

DB の伸びを抑えるため、置き場は、置いて日のたった画像を WebP（非可逆）に縮めて差し替える（2.3.0 から。`crates/server/src/shrink.rs`。決めは t-qka5 の plan-2: HUMAN が量の線・14 日・質 60 を選び、1 回の大きさは DevOps の CPU負荷が高い試しの線に合わせた）。

| 決まり | 既定 | 設定（環境変数） |
|---|---|---|
| 縮めるか | 縮める | `ARTIFACT_SHELF_SHRINK`（`on`・`off`） |
| 候補 | 置いて 14 日を過ぎ、まだ縮めも飛ばしもしていない `png`・`jpg`・`jpeg` の file | `ARTIFACT_SHELF_SHRINK_DAYS`（1〜3650） |
| きっかけ | 候補の大きさの合計が 50 MiB を越えた時 | `ARTIFACT_SHELF_SHRINK_THRESHOLD_MIB`（1 以上） |
| 質 | WebP の質 60 | `ARTIFACT_SHELF_SHRINK_QUALITY`（1〜100） |
| 1 回 | 古い順に 100 件まで、1 件ずつ。30 秒を過ぎたら、その件を終えて止める（どの回も 1 件は進める） | 無し |
| 回の間 | 10 分。候補が 0 になるまで回を続ける | 無し |

- 合計を引くのは、ページか file を置いた後（答えを返した後、裏で）と、起きた時。引くのは 1 分に 1 度まで（索引 `files_shrinkable` だけで引ける。body を読まない）。
- 1 件: 元の byte を読む接続で読み、縮める計算だけを子の process（自分の binary を `artifact-shelf-server shrink` の役で起こした物。DB を開かない）にさせる。子は stdin で元を受け、stdout に WebP を返す。大きな画像の memory の山を server の外に置き、memory が尽きても止められるのが子になるよう、子は起きた時に自分の `oom_score_adj` を 1000 にする（Linux）。
  - JPEG の EXIF の向きは画素に当て、色の profile（ICC）は、RGB の profile だけ WebP に入れて残す（画素は RGB か RGBA にして縮めるので、CMYK・gray の profile は落とす）。ほかの EXIF（位置など）は落とす。透けの無い画像には透けの層を付けない。
  - 縮めた物が元より小さければ、書く接続の 1 つの短い取引で差し替え、元の大きさ・SHA-256・`Content-Type` を表 `file_shrinks` に残す。読んだ時と SHA-256 が違えば（その間に消された・替わった）替えない。元の中身は残さない（戻すのは、縮める前のバックアップから。[動かす](run.md) の「縮めた画像を戻す」）。
  - 縮めずに二度と見ない物（訳を `file_shrinks` に残す）: 画素が 1600 万を越える・辺が 16383 を越える（`large`）・動く png（`animated`）・縮めても小さくならない（`bigger`）・子が 2 度落ちた（`failed`。子が落ちる・60 秒を過ぎるのが 1 度目なら、次の回で試し直す。子を起こせない・待てない時は file のせいでないので、印を付けずに回を止める）・書き戻した（`restored`）。
- 回の結果は、記録（`/api/logs`）に 1 行（`shrink run shrunk=… saved=… skipped=… failed=… seconds=…`）と、この道に残す。止める合図を受けたら、走っている子を止めて回を終える。
- 縮めた file の URL・名・番号は替わらず、中身の道は `Content-Type: image/webp` で返す（下の「file の中身」）。ページの `<img>` はそのまま映る。

`GET /api/shrink` は、縮めの今の様子を返す。

- `enabled`・`thresholdBytes`・`quality`・`ageDays`: 設定。`enabled` が false でも、ほかの欄は答える。
- `running`: 今、回が動いているか。
- `pendingCount`・`pendingBytes`: 今の候補の件数と大きさの合計（読む時の DB から）。
- `shrunkCount`・`savedBytes`・`lastShrunkAt`: これまでに縮めた file の数・減った byte の数（元の大きさの分かる物だけ）・いちばん新しく縮めた時刻（DB から。起こし直しても残る）。
- `lastRun`: 置き場が起きてから終えた、いちばん新しい回（`startedAt`・`finishedAt`・`shrunk`・`savedBytes`・`skipped`・`failed`、見終える前に止めた時は `stopped`（`time-limit`・`closing`・`db: …`・`spawn: …`・`wait: …`。`db`・`spawn`・`wait` で止めた時は、続けずに次のきっかけを待つ））。起こし直すと消える。
- 読む接続・誤りは `ListPages` と同じ。

## file を消す（DeleteFiles）

`DELETE /api/files?project=…[&key=…][&name=<語>.<拡張子>[&n=…]]`。合う file をみな消す（戻せない）。答えは 200 の `{"removed":[path…]}`（置いた順。合う物が無ければ空）。

- `project` は要る（`.`・`..` は 400）。`key`・`name`・`n` は、書けば絞る。`name` だけでもよい（project の中の、その名をみな）。`n` には `key` と `name` が要る（無ければ 400「n を書くときは key と name も書く」）。`name` の形は file を置く時と同じ（違えば生成した層が 400）。
- 消した file の番号は、消した時刻（残す字）と `files_removed` に残し、2 度使わない（中身の URL は 410）。ページは消えない（ページを消しても file は消えない）。送り手の行は残る。
- 書く接続・誤り・`Origin` はページを消す時と同じ。消した時は、新着の知らせを送らない。

## メッセージの記録

メッセージの記録の操作（`PutMessage`・`ListMessages`・`GetMessageFacets`）と、新着の知らせの `message-record` は無い（pagetray の 1.1.0〜2.1.1 が持った物。メッセージの記録は message-records（前の名 pagetray）に残す）。その道（`/api/messages`・`/api/messages/facets`・`/api/projects/{project}/messages/{id}`）は、知らない道の 404 `UnknownOperationException`。

## 新着の知らせ（SSE）

`GET /api/events`（手の道。`text/event-stream`）。聞き始めた後に、置いた・書いた物の記録を 1 件ずつ流す（`crates/server/src/events.rs`）。

| 起きた事 | event の名 | data |
|---|---|---|
| ページを置いた（`CreatePage`） | 無し（前からの受け手は、これだけを読む） | ページの記録（`ListPages` の行と同じ。`url`・`Location` は入らない） |
| file を置いた（`CreateFile`） | `file` | file の記録（`ListFiles` の行と同じ） |
| 返事の状態を書いた（`SetReplyState`。替わらなかった時も） | `reply` | 書いた後のページの記録（答えと同じ） |
| レビューの印を書いた（`AddReviewMarks`。替わらなかった時も） | `review` | 書いた後のページの記録（答えと同じ） |

- 断った書き込み（400・404・409 など）と、消した時（`DeletePages`・`DeleteFiles`）は送らない。答えの記録に直せてから送る（直せずに 500 を返す書き込みは知らせない）。
- 記録の形は API の答えと同じ camelCase（`createdAt`・`askedAt`・`waitsOn`・`sender.resolvedAt` など。時刻は答えと同じ字）。
- broadcast の channel（容量 64）。聞き手が無くても失敗にしない。遅れて取りこぼした聞き手は、捨てた分を飛ばして続ける（画面は一覧を読み直せば出る）。keep-alive は axum の既定（15 秒ごとの注釈の行）。
- 守りの層は、ほかの道と同じ（`Host` を見る。時間切れは答えの頭までなので、流し続ける本文には掛からない）。

## 画面

artifact-shelf は画面を持たない（pagetray が 2.0.0 で外し、callboard に移した）。ページの一覧は、画面のサーバー [lightboard](https://github.com/uraitakahito/lightboard)（castlist・artifact-shelf・message-records・four-keys などの画面をまとめて出す。前の callboard の作り直しで、0.4.0 から出していた物を引き継いだ）が、この API を通して出す（`http://127.0.0.1:8803/pages/`）。

- 前の画面の道（`/`・`/{project}/`・`/{project}/{key}/`・`/messages`。引数が付いていても）は 404 で、画面（HTML）を返さない。lightboard へ送る redirect も無い（古い URL は閉じる）。
- 置いたページの本文と file の中身の URL は、前のまま開く（下の「ページの本文」「file の中身」）。

## 起こし方

起こす binary は `artifact-shelf-server`（`crates/server/src/main.rs`）。image（`Containerfile`）に `/artifact-shelf-server` の名で入る（[release を出す](release.md)）。

- 起こす時は引数を付けない。ほかの引数を付けると、使い方を出して 2 で終わる。引数を取るのは 2 つの役だけ: `shrink`（縮めの子。server が自分で起こす。上の「古い画像を縮める」）と `unshrink <バックアップ>`（縮めた画像を書き戻す。[動かす](run.md) の「縮めた画像を戻す」）。使い方の 1 行は、環境の言語（`LC_ALL` → `LC_MESSAGES` → `LANG` の初めの空でない値。`C`・`POSIX` は英語）で出し、無ければ英語（pagetray 2.1.0 から）。
- 環境変数: `ARTIFACT_SHELF_DB`（既定 `/data/pages.db`）・`ARTIFACT_SHELF_LISTEN`（既定 `0.0.0.0:8080`）・`ARTIFACT_SHELF_CASTLIST_URL`（上の「送り手」）・`ARTIFACT_SHELF_SHRINK` などの縮めの設定（上の「古い画像を縮める」）。
- 起きずに 1 で終わる物: castlist の設定か縮めの設定の形が違う時（stderr に訳を書き、DB も記録の置き場も作らない）と、DB を開けない時（後のバージョンの DB を含む。下の「データ」。記録の置き場に訳を残す）。
- 記録の置き場は DB の隣の `logs/`（大きさで回す記録の file・終わり方の印・生きている印。[動かす](run.md) の「落ちた後に調べる」）。起きて初めに前の回の終わり方の行（`previous: …`）、待ち受けたら起きた行（`artifact-shelf <バージョン> listen=… db=… shrink=on threshold=50MiB quality=60 days=14`（縮めを止めれば ` shrink=off`）。castlist を設定すれば後ろに ` castlist=…`）。
- 問い合わせごとの 1 行（method・uri・status・latency）は記録の file にだけ書き、stdout には出さない（下の「守りの層」）。
- SIGTERM と SIGINT で新しい問い合わせを断り、新着の知らせの流れを閉じ、走っている物を終えてから閉じる（印は `signal` と `stopped`）。知らせの流れは聞き手が切るまで続くので、閉じないと止まらない。走っている物を待つのは 3 秒（`SHUTDOWN_WAIT`。問い合わせの時間切れ 5 秒と、container を止める命令が SIGKILL を送るまでの待ちより短い）まで。過ぎたら記録に `stop wait exceeded wait=3s` を書き、DB を閉じて 0 で終わる（印は `stopped`。固まって切られた時と見分けられる）。ただし、バックアップを作っている間に合図が来ると、DB を閉じるのはバックアップを作り終えるまで待つ（その分は上限に入らない）。
- 記録の書き手は `crates/server/src/runlog.rs`。
- 試験: 本物の binary を空いた port で起こす物は `crates/server/tests/server.rs`（守りの層・backup・止め方・起きた行）と `crates/server/tests/runlog.rs`（前の回の終わり方・問い合わせの行・logs・上限で回る）。道具は `crates/server/tests/common/server.rs`。backup と logs の中身は `crates/server/tests/backup.rs`（Router を直に呼ぶ）。

## ページの本文

`GET /{project}/{key}/{kind}-{n}.html`（手の道）。

- 形の合わない URL（`kind` が名の形でない・`n` が頭に 0 のある数や 0・`.html` でない）は 404 `NotFound`。
- 置いたページは 200 で、置いたままの byte。`Content-Type: text/html; charset=utf-8`・`Content-Security-Policy: sandbox allow-scripts`（隔てた枠として出す。ページの中の script は動くが、置き場の名で API を呼べない）・`X-Content-Type-Options: nosniff`。
- 無いページは 404 `NotFound`、消したページは 410 `Gone`（`message` に消した時刻）。

## file の中身

`GET /{project}/{key}/files/{語}-{n}.{拡張子}`（手の道）。

- 形の合わない URL（語が名の形でない・受けない拡張子（大文字も）・`n` が頭に 0 のある数や 0）は 404 `NotFound`。
- 置いた file は 200 で、置いたままの byte（置き場が縮めた file は縮めた byte で、`Content-Type` は `image/webp`）。`Content-Type` は置いた時に表で決めた物・`Content-Security-Policy: sandbox`（直に開いても中の script を動かさない）・`X-Content-Type-Options: nosniff`。
- `Cache-Control`: 中身が後で替わりうる file（`png`・`jpg`・`jpeg` で、まだ縮めていない物は縮めうる。縮めた物は書き戻しうる）は `max-age=86400`（1 日。2.3.0 から）。ほかは `max-age=31536000, immutable`（中身はもう替わらない。上げ直すと次の番号。縮めを飛ばした・書き戻した物も、二度と縮めないので替わらない）。
- 無い file は 404 `NotFound`、消した file は 410 `Gone`（`message` に消した時刻）。読む接続を待ちきれなければ 503、DB の誤りは 500。
- ページの本文の道と段の数が違うので、種類 `files` のページ（`/{project}/{key}/files-1.html`）とぶつからない。

## 守りの層

生成した道と手の道の前に、外から順に掛ける（`crates/server/src/guard.rs`。castlist と同じ作り）。断る答えは restJson1 の形。

| 順 | 守り | 振る舞い |
|---|---|---|
| 1 | 頭の印 | どの答えにも `X-Content-Type-Options: nosniff` と `Referrer-Policy: no-referrer`。CSP は、本文の道が自分で付ける（上の「ページの本文」「file の中身」） |
| 2 | 問い合わせの記録 | 1 つにつき 1 行（method・uri・status・latency。tower-http の TraceLayer）。記録の file にだけ書き、stdout には出さない。断った物も残る |
| 3 | Host と Origin | `Host`（port を外して）が 127.0.0.1・localhost でない要求と、`GET`・`HEAD` のほかで `Origin` の付いた要求は、403 `Forbidden`。例外は無い（`Origin` が置き場自身の `http://<Host>` でも、`Origin: null` でも 403。画面の form が file を上げる要求だけを通す例外は、pagetray 2.0.0 で画面と一緒に無くした） |
| 3 | HEAD | `GET` にして通し、本文を捨てる（生成した骨の道は GET だけなので、ここで揃える）。手の道が重い仕事をしないよう、HEAD だったことを要求の印で渡す（`GET /api/backup` は作らずに header だけを返す。上の「手の道」） |
| 4 | 時間切れ | 答えの頭まで 5 秒（`REQUEST_TIMEOUT`）を過ぎれば 503 `Unavailable`（待っている物は捨てる）。`GET /api/backup` だけは 120 秒（`BACKUP_TIMEOUT`。DB をまるごと写し終えてから頭を返すので、DB の大きさに応じて長くかかる）。本文を送る間は数えないので、大きな backup の file や新着の知らせの流れを途中で切らない。試験は `Config` で短くする。接続を待つ長さ（書く `WRITE_WAIT` 2 秒・読む `READ_WAIT` 3 秒）は、これより短くする（混んでいる時に「混んでいる」の 503 が先に答える。`crates/server/tests/guard.rs` で止めている） |
| 5 | 本文の上限 | 16 MiB（`MAX_BODY`。ページも file も）。`Content-Length` で超えると言う要求は読まずに、大きさを言わずに流す要求は 16 MiB まで読んで、413 `PayloadTooLarge`（何も置かない）。ちょうど 16 MiB は通る。生成した層は本文をみな読んでから引数にするので、ここで読んでおく（smithy-rs の生成した層にも本文の上限の設定があるが、既定は上限無しで、超えた時の答えが 413 にならない）。本文を読む間も、外の層の 5 秒の時間切れに数える（送り手は同じ host の中の roster・CLI・lightboard なので、16 MiB でも 5 秒よりずっと短く届く。遅い送り手に書く接続を握らせない利点もある） |

## データ

- DB は SQLite で、表は `crates/server/migrations/` の SQL で作る（[DB の作り](db.md)）。縮めの記録（表 `file_shrinks`。移行 0005）は 2.3.0 から。
- 接続は castlist と同じ: 書く接続は 1 本（`WRITE_WAIT` 2 秒まで待つ）、読む接続は読むだけの 4 本（`READ_WAIT` 3 秒）。どの接続も WAL・`foreign_keys`・`recursive_triggers`・`busy_timeout` 5 秒・一時の物は memory。開く時に移行を当て、`foreign_key_check` に崩れがあれば開かない。
- pagetray の DB（2.1.1 まで）は、そのまま開ける。開く時に移行 0003 がメッセージの記録の表を外す（[動かす](run.md) の「pagetray の DB から移る」）。
- `_sqlx_migrations` に、`crates/server/migrations/` に無いバージョンか、中身の写しの違うバージョンがある DB は、開かない（sqlx の移行が、当てる前に突き合わせて断る）。移行は 1 つも当てないが、記録の置き場（`logs/`）と WAL の file（`-wal`・`-shm`）は書く。無いバージョンがこの server の最も新しいバージョンより後なら、後のバージョン（移行を足したバージョン）が書いた DB として、「この server より新しいバージョンの DB。…書いたバージョンの image で起こす」の訳で断る。ほかは「DB の移行に落ちた: …」。binary は 1 で終わる。試験は `crates/server/tests/migrations.rs`（出した migrations の中身が 1 byte も替わっていないことも見る）。

## 定義の取り方

- artifact-shelf の定義は `model/model/artifact-shelf.smithy`（名前空間 `ai.artifactshelf`）。共通の形 `ai.common` は castlist の `model/model/common.smithy` を使う。
- `ci/gen.sh` が、castlist の release の tag（今は `v5.1.1`）の `common.smithy`・`castlist.smithy`・`sessions.smithy` を `model/castlist/` に取り、`ci/gen.sh` に固めた SHA-256 と合うかを見てから置く。tag と 3 つの digest は `ci/gen.sh` の 1 か所に書く。取った定義は commit するので、`ci/gen.sh --check` は castlist に取りに行かず、入れてある物が digest と合うかを見る。
- 1 つの Smithy の build から、3 つの crate を作る: artifact-shelf の server の骨（`crates/artifact-shelf-sdk/`。smithy-rs の codegen-server 0.1.40・`http-1x`・`publicConstrainedTypes: false`）と、castlist を呼ぶ crate（`crates/castlist-client/`。codegen-client 0.1.40 の `rust-client-codegen`。http 1 の形）と、artifact-shelf を呼ぶ crate（`crates/artifact-shelf-client/`。同じ `rust-client-codegen` を、`model/smithy-build.json` の `rust-client-codegen::artifact-shelf-client`（`<plugin>::<名>`）の名でもう 1 度使う）。castlist を呼ぶ crate は送り手を castlist に聞く処理（上の「送り手」）で、artifact-shelf を呼ぶ crate は人が打つ CLI（[CLI](cli.md)）で使う。
- 呼ぶ側の 2 つの crate の既定の features から、https の client（rustls・aws-lc）を外す（`ci/gen.sh` が `Cargo.toml` の 1 行を替える）。artifact-shelf が castlist を呼ぶのも、CLI が artifact-shelf を呼ぶのも同じ host の中の `http://` だけなので、TLS の crate を build しない。HTTP の client は、使う側が設定で渡す（TLS の無い HTTP/1.1。上の「送り手」）。castlist を 1 度呼べること・1 秒の時間切れ・送り直さないことは、`crates/server/tests/senders.rs` が偽の castlist で止める。
- 例（`@httpRequestTests`・`@httpResponseTests`）の id は、castlist の定義と 1 つの model に入るので重なれない。artifact-shelf の物は頭に `ArtifactShelf` を付ける。
