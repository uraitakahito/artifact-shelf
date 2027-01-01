# 用語集

artifact-shelf の文書と code で使う語を、1 か所に並べる。語を足す・替える時は、先にここを直し、文書と code をそれに合わせる。

- **語**: 文書で使う語。かっこの中は、英語の本と code で使う語。
- **code の名**: 型・欄・表・命令・環境変数など。無ければ「—」。
- **使わない言い方**: 前に使っていた語や、ほかの物と紛れる語。文書にも註にも書かない。

[roster](https://github.com/uraitakahito/roster) の語（メンバー・依頼書・控えなど）は、roster の docs にある。

## 置き場の物

| 語 | code の名 | 意味 | 使わない言い方 |
|---|---|---|---|
| 置き場（store） | — | ページと file を DB に持ち、番号を付けて返す、このサーバーのこと | pagestore |
| サーバー（server） | `artifact-shelf-server` | 置き場の本体。container の中で動く binary | — |
| CLI | `artifact-shelf` | 置き場を端末から操作する命令 | — |
| ページ（page） | `pages` | 置き場に置く HTML 1 枚。置き直すと、別の番号の別のページになる | Artifact |
| 本文（body） | `body` | ページの HTML そのもの | — |
| ページの記録（page record） | `ai.artifactshelf#Page` | ページ 1 枚の、本文を除いた欄（project・Key・種類・番号・題・役割・workspace・時刻・大きさ・path。返事の状態を書いたページには、その時刻も。送り手を記録したページには、送り手も） | メタデータ |
| 返事の状態（reply state） | `asked_at`・`answered_at` | 返事が要るページに、呼ぶ側が書く状態。返事待ち（`waiting`。求めて、まだ答えていない）か、答えた（`answered`）。書いていないページは、返事を求めていない | — |
| 待ちの相手（waiting party） | `waits_on`・`on` | 返事の状態が、誰の返事を待つか。HUMAN（`pm`。2.2.0 から新しい名 `ceo` も受け、同じ相手。DB では空）・レビューのメンバー（`review`）・TPM メンバー（`tpm`）。「返事待ち」「答えた」と言う時は、HUMAN の物 | — |
| レビューの判定（verdict） | `verdict` | レビューのページに、呼ぶ側が書く判定。Approved（`approve`。問題なし）・Concerns（`concerns`。気になる所あり）・Needs changes（`reject`。直しが要る）・Not assessed（`not-assessed`。判じられない）。字は日本語の文の中でも英語のまま書く（2026-12-25 まで「よい」「気になる所あり」「直すべき」「見られなかった」） | — |
| 見た物（target） | `page_targets`・`targets` | レビューのページが見た物・レビューの依頼書が見てほしい物。置き場のページの path か、`https://` の URL（PR など）。1 枚にいくつでも | — |
| レビュー待ち（awaiting review） | `on=review` | レビューのメンバーの判定を待っている状態。レビューの依頼書に付き、判定が返ると「レビュー済み」になる | — |
| 上げた（escalated） | `on=tpm` | レビューの判定を受けずに、課題のメンバーが TPM メンバーへ上げ、まだ決まっていない状態。レビューのページに付き、決まると「決まった」になる | — |
| project | `project` | ページをまとめる、いちばん上の名。`roster` は、project の folder の path から作る | — |
| Key | `key` | 課題の名（`AI-22` など）。project の下でページをまとめる | 鍵 |
| 種類（kind） | `kind` | ページの種類の名（`plan`・`result` など）。名の一覧は、呼ぶ側が決める | type |
| 番号（number） | `n` | project・Key・種類ごとに、置き場が 1 から付ける数。消した番号は 2 度使わない | version |
| 役割（role） | `role` | ページを置いた人の役割の名（`tpm`・`human` など） | — |
| workspace | `workspace` | ページを置いた人の居場所の ID | — |
| castlist | `ARTIFACT_SHELF_CASTLIST_URL` | artifact-shelf を動かす環境で、別の container として動くサーバー。セッション（Claude Code の session 1 つ・HUMAN）ごとに、本当の id と名を持つ。置き場は、置かれる時に、送り手が誰かを castlist に聞く（聞く先は `ARTIFACT_SHELF_CASTLIST_URL`） | — |
| セッション（session） | `session` | castlist が本当の id と名を付けた、置く人 1 人（Claude Code の session 1 つか、HUMAN） | 「アクター」（前の名。古い名 `actor` は 2.0.0 で落とした） |
| 付随する id（attached id） | `sessionIssuer`・`sessionRef`（DB の列は `session_issuer`・`session_ref`。1.x までは `actor_*`） | ほかの道具が持つ、セッションを指す id（`<種類>:<値>`。`claude.session:…` など）と、それを出した物（`tpm` など）。本当の id への引き当ては castlist がする | — |
| 送り手（sender） | `senders` | ページか file を置いた時の、付随する id と、その時に castlist が答えたセッション（id・名・種類）。castlist に聞かなかった送り手は「未確認」。足すだけで、書き換えも消しもしない | — |
| file | `files` | ページから参照する file（画像・PDF・字の file）1 つ。置き直すと、別の番号の別の file になる | — |
| 縮める（shrink） | `file_shrinks`・`GET /api/shrink`・`ARTIFACT_SHELF_SHRINK` | 置いて日のたった画像（png・jpg）を、置き場が WebP に縮めて差し替えること（2.3.0 から）。名・番号・URL は替わらず、中身と `type`・`size`・`sha256` が縮めた物になる。元の大きさ・SHA-256・`Content-Type` と、縮めない訳は `file_shrinks` に残す | 圧縮（png の可逆の圧縮と紛れる） |
| 縮めの候補（shrink candidate） | — | まだ縮めも飛ばしもしていない、置いて決まった日数を過ぎた png・jpg。大きさの合計が線を越えると、置き場は縮めを始める | — |
| 縮めの子（shrink child） | `artifact-shelf-server shrink` | 縮める計算だけをする、server が自分の binary を起こした別の process。DB を開かず、stdin で元を受けて stdout に WebP を返す | — |
| 消した番号（removed number） | `removed`・`files_removed` | 消したページと file の番号。本文は持たない。同じ番号を 2 度使わないためと、消した URL に `410` を返すために残す | — |
| 全文の索引（full-text index） | `pages_fts` | ページの題と本文の字を、3 字ずつに切って引けるようにした索引（SQLite の FTS5）。探す欄の語は、ここで引く | — |
| 移行（migration） | `crates/server/migrations/` | DB の表を作る・変える SQL。サーバーが起きる時に、まだ当てていない物を番号の順に当てる。当てた物は変えない | — |
| バックアップ（backup） | `artifact-shelf backup` | DB をそのまま写した、SQLite の file 1 つ | 写し |

## 外に出す文

| 語 | code の名 | 意味 | 使わない言い方 |
|---|---|---|---|
| 外に出す文（user-facing text） | `crates/server/locales/`・`crates/cli/locales/` | 呼ぶ側と人に向けて出す文: API の誤りの `message`・サーバーの使い方の行・CLI の help と出力。日本語と英語を、言語ごとの file に持つ。記録（log）の行は入らない | — |
| 文の鍵（message key） | `text("…")` | 外に出す文の file の中で、文 1 つを指す名（`page-not-found`・`out-more` など）。コードは、この名で文を引く。課題の名の Key（上の「置き場の物」）とは別の物で、秘密の鍵（token など）とも別の物。文書では、いつも「文の鍵」と書く | 鍵（頭に何も付けない形。Key と紛れる）・メッセージの鍵（message-records のメッセージの記録と紛れる） |

## API

| 語 | code の名 | 意味 | 使わない言い方 |
|---|---|---|---|
| API | `/api/…` | 置き場が、呼ぶ側に向けて開けている HTTP の受け先の全体 | 口 |
| エンドポイント（endpoint） | — | API の受け先の 1 つ 1 つ（`GET /api/pages` など） | 口 |
| API の仕様（API specification） | `docs/src/api.md` | 呼ぶ側が頼ってよい形を書いた章 | 口の約束 |
| API のバージョン（API version） | — | pagetray の 0.8.x までの API の形のバージョンの数。どの答えにも header `Pagetray-Api` で付いていた。pagetray の 1.0.0 からの API（artifact-shelf も同じ）には無く、形の替わりは、定義の release の tag との `smithy diff`（`ci/gen.sh --diff`）が守る | 口のバージョン |
| 呼ぶ側（caller） | — | API を呼ぶ物（CLI・`roster page` など） | クライアント |

## 画面

artifact-shelf は画面を持たない。ページの一覧は画面のサーバー lightboard（`http://127.0.0.1:8803/pages/`）にあり、画面の語は、lightboard の docs（[画面](https://uraitakahito.github.io/lightboard/screens.html)）にある。artifact-shelf の文書は、API が画面に渡す物を言う時だけ、その語を使う。

前に使っていた画面の言い方（右の枠・サイドメニュー）は、artifact-shelf の文書にも書かない（`crates/server/tests/terms.rs` が見る）。
