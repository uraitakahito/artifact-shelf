# CLI（artifact-shelf）が出す字（日本語）。英語は ../en/main.ftl（同じ鍵と、同じ値の名。試験が突き合わせる）。
# 文は 1 行に書く（鍵 = 文）。help の字を替える時は、試験の写し（tests/fixtures/help/ja/）も一緒に直す。
# 節は大きく 2 つ: help の字（初めの 3 つの節。鍵は、コードが命令の木から機械で作る。src/help.rs）と、
# 出力の字（終わりの節。コードが鍵を字で名指す。src/i18n.rs の text・text_with）。

## help: 命令の説明（help-<命令の道>）と、引数の説明（help-<命令の道>-<引数の id>）。
## いちばん上の命令は help-artifact-shelf で、その引数（どの命令にも付く）は help-<引数の id>。引数の id の `_` は `-` に替える。


help-artifact-shelf = ページと file の置き場（artifact-shelf）を操作する
help-url = 置き場の URL
help-lang = 言語（無ければ、環境変数 ARTIFACT_SHELF_LANG・LC_ALL・LC_MESSAGES・LANG から決める。どれも無ければ英語）

help-status = 置き場が生きているかと、サーバーのバージョンを見る
help-status-json = JSON で出す

help-page = ページを探す・読む・置く・消す

help-page-list = ページを絞って探す（新しい順）
help-page-list-project = project の名（`.` は、今いる folder の path から作る）。無ければ、どの project も
help-page-list-key = 課題の Key
help-page-list-kind = 種類（brief・plan・result など）
help-page-list-role = 置いたメンバーの役割
help-page-list-workspace = 置いたメンバーの居場所
help-page-list-q = 題と本文の字を探す
help-page-list-reply = 返事の状態で絞る（waiting は返事待ち、answered は答えた物だけ）
help-page-list-on = --reply で絞る時の待ちの相手（既定は pm）
help-page-list-verdict = レビューの判定で絞る
help-page-list-oldest = 古い順に出す
help-page-list-limit = 出す件数（1〜1000）。続きがあれば、続きの印を stderr に出す
help-page-list-next-token = 前の答えの続き（前に出た続きの印をそのまま書く。同じ並びの物だけ）
help-page-list-json = JSON で出す。欄を `key,url` のように名指すと、その欄だけ

help-page-view = ページの本文を出す
help-page-view-page = ページの URL か、`<project>/<key>/<種類>-<番号>`
help-page-view-web = 本文を出さずに、browser で開く
help-page-view-output = 本文を file に書く

help-page-put = ページを置く（番号は置き場が決める。置き直すと次の番号になる）
help-page-put-file = 置く HTML の file（`-` は stdin）
help-page-put-project = project の名（`.` は、今いる folder の path から作る）
help-page-put-key = 課題の Key
help-page-put-kind = 種類（brief・plan・result など。英小文字で始まり、英小文字・数字・- で 32 字まで）
help-page-put-role = 置く人の役割
help-page-put-workspace = 置く人の居場所
help-page-put-json = 置いたページの記録を JSON で出す（既定は URL だけ）

help-page-delete = ページを消す（戻せない）。まず消す物を一覧で出し、--yes を付けた時だけ消す
help-page-delete-pages = 消すページの URL か、`<project>/<key>/<種類>-<番号>`（`-` で始まる名は、URL で書くか `--` の後ろに書く）
help-page-delete-project = この project のページを消す（--key が無ければ、project のページをみな）。環境変数からは読まない
help-page-delete-key = この Key のページだけ
help-page-delete-kind = この種類のページだけ
help-page-delete-yes = 一覧を見せるだけでなく、本当に消す

help-page-reply = ページの返事の状態（返事待ち・答えた）を書く
help-page-reply-page = ページの URL か、`<project>/<key>/<種類>-<番号>`
help-page-reply-waiting = 返事待ちにする
help-page-reply-answered = 答えたにする
help-page-reply-on = 待ちの相手（既定は pm）。答えたにする時は、この相手を待っているページだけが替わる
help-page-reply-json = ページの記録を JSON で出す（既定は、状態と URL の 1 行）

help-page-watch = ページが置かれるたびに 1 行出す（止めるまで待ち続ける）
help-page-watch-json = 1 件を 1 行の JSON で出す

help-file = file（画像・PDF・字の file）を探す・読む・置く・消す

help-file-list = file を絞って探す（新しい順）
help-file-list-project = project の名（`.` は、今いる folder の path から作る）。無ければ、どの project も
help-file-list-key = 課題の Key
help-file-list-role = 置いたメンバーの役割
help-file-list-workspace = 置いたメンバーの居場所
help-file-list-q = 名（`<語>.<拡張子>`）の字を探す
help-file-list-oldest = 古い順に出す
help-file-list-limit = 出す件数（1〜1000）。続きがあれば、続きの印を stderr に出す
help-file-list-next-token = 前の答えの続き（前に出た続きの印をそのまま書く。同じ並びの物だけ）
help-file-list-json = JSON で出す。欄を `name,url` のように名指すと、その欄だけ

help-file-view = file の中身を出す（画像と PDF は、端末には出さない。-o か pipe で）
help-file-view-file = file の URL か、`<project>/<key>/files/<語>-<番号>.<拡張子>`
help-file-view-output = 中身を file に書く

help-file-put = file を置く（番号は置き場が決める。同じ名で置き直すと次の番号になる）
help-file-put-file = 置く file
help-file-put-project = project の名（`.` は、今いる folder の path から作る）
help-file-put-key = 課題の Key
help-file-put-name = 置く名（`<語>.<拡張子>`）。無ければ、file の名から作る
help-file-put-role = 置く人の役割
help-file-put-workspace = 置く人の居場所
help-file-put-reviewed = 中身を開いて、秘密や個人の情報が写っていないかを見た（画像と PDF に要る）
help-file-put-allow-secret = 字の file に秘密の形があっても置く
help-file-put-json = 置いた file の記録を JSON で出す（既定は URL と、ページからの参照）

help-file-delete = file を消す（戻せない）。まず消す物を一覧で出し、--yes を付けた時だけ消す
help-file-delete-files = 消す file の URL か、`<project>/<key>/files/<語>-<番号>.<拡張子>`（`-` で始まる名は、URL で書くか `--` の後ろに書く）
help-file-delete-project = この project の file を消す（--key が無ければ、project の file をみな）。環境変数からは読まない
help-file-delete-key = この Key の file だけ
help-file-delete-name = この名（`<語>.<拡張子>`）の file だけ（どの番号も）
help-file-delete-yes = 一覧を見せるだけでなく、本当に消す

help-backup = DB のバックアップ（SQLite の file 1 つ）を取る
help-backup-output = バックアップを書く file（置かれたページの本文と file の中身がみな入る。repo にも CI にも置かない）

help-api = 置き場の API を直に呼ぶ（命令がまだ無い操作にも届く）
help-api-path = 置き場の中の path（`/api/pages` など）
help-api-method = HTTP の method（既定は GET。--input があれば POST）
help-api-fields = query の引数（`名=値`。何度でも書ける）
help-api-input = 要求の本文にする file（`-` は stdin）
help-api-content-type = 本文の種類（ページを置く時は text/html、file を置く時は file の種類）

help-completion = shell の補完の script を出す
help-completion-shell = shell の名

## help: 引数の値の名（value-<引数の id>）。この鍵が在る引数だけ、値の名を差し替える（無い引数は、コードに書いた名のまま）。

value-project = 名
value-name = 名
value-role = 役割
value-kind = 種類
value-q = 語
value-reply = 状態
value-on = 相手
value-verdict = 判定
value-limit = 件
value-next-token = 印
value-json = 欄
value-fields = 名=値

## help: 選ぶ値の説明（choice-<値の型>-<値>）。--help の「Possible values:」と、zsh・fish の補完に出る。

choice-reply-waiting = 返事待ち（求めて、まだ答えていない）
choice-reply-answered = 答えた
choice-party-pm = HUMAN（書かない時と同じ）
choice-party-review = レビューのメンバー（レビューの依頼書）
choice-party-tpm = TPM メンバー（判定を受けずに上げたレビュー）
choice-verdict-approve = Approved（問題なし）
choice-verdict-concerns = Concerns（気になる所あり）
choice-verdict-reject = Needs changes（直しが要る）
choice-verdict-not-assessed = Not assessed（判じられない）

## 出力の字（stdout・stderr に出す文。out-<何の文か>）。コードが鍵を字で名指して引く（src/i18n.rs の text・text_with）。
## 日本語の字を替える時は、試験の写しの表（src/i18n.rs の JA_OUTPUT）も一緒に直す（roster とメンバーが、この日本語を読む）。
## 頭の「artifact-shelf: 」と行の終わりの改行は、コードが足す。行をまたぐ出力は、行ごとの鍵に分ける。物の名や数え方（枚・個）を
## 値で埋めて文を使い回さない（言語で語順が変わるので、ページの文と file の文を分ける）。

# 置き場に頼む所（src/client.rs）。out-refused の what は「何をしようとしたか」の文（…-refused の鍵）、message は置き場の言う訳。
out-url-not-http = 置き場の URL は http:// で始める（相手は、この Mac の中の置き場だけ）: { $url }
out-refused = { $what }（{ $status } { $kind }）: { $message }
out-no-answer-in-time = { $seconds } 秒で答えが無い
out-request-unbuildable = 要求を組めない: { $error }
out-request-unbuildable-uri = 要求を組めない（{ $uri }）: { $error }
out-not-api-shape = 置き場（{ $url }）の答えが、API の形でない（置き場の URL が違う？）: { $error }
out-down = 置き場（{ $url }）が応えない: { $why }
out-content-type-not-header = 本文の種類（--content-type）を header にできない（{ $value }）: { $error }
out-answer-unreadable-in-time = 置き場の答えを読めない: 10 秒で読み終えない
out-answer-unreadable = 置き場の答えを読めない: { $error }
out-answer-stalled = 置き場の答えが { $seconds } 秒届かない（途中で止まった）
out-answer-cut = 置き場の答えが途中で切れた: { $error }
out-unknown-operation = 置き場（{ $url }）が、この CLI（artifact-shelf { $version }）の呼ぶ操作を知らない（置き場のバージョンが古い）。置き場を上げて、バージョンを合わせる

# どの命令にも（src/main.rs・src/output.rs）
out-cannot-start = 動かせない: { $error }
out-cannot-write-output = 出力を書けない: { $error }
out-stdin-unreadable = stdin を読めない: { $error }
out-file-unreadable = file を読めない（{ $file }）: { $error }
out-cannot-write-file = file に書けない（{ $file }）: { $error }
out-no-delete = ARTIFACT_SHELF_NO_DELETE が付いているので、消さない（何も消していない）
out-browser-failed = { $program } が開けなかった（{ $status }）: { $url }
out-browser-unrunnable = { $program } を動かせない（{ $error }）。URL: { $url }
out-json-unknown-field = --json に無い欄: { $field }（選べるのは { $fields }）
out-project-here-unknown = 今いる folder がわからない: { $error }
out-project-name = project の名は、英数字と . _ - で 255 字まで: { $name }

# status
out-status-refused = 置き場が生きていると答えなかった
out-status-store = 置き場: { $url }（{ $state }）
out-status-alive = 生きている
out-status-server-version = サーバーのバージョン: { $version }
out-status-cli-version = artifact-shelf のバージョン: { $version }

# backup
out-backup-refused = 置き場が DB のバックアップを返さなかった
out-backup-cannot-write = バックアップを書けない（{ $file }）: { $error }
out-backup-not-sqlite = SQLite の file でない
out-backup-stopped = 合図（{ $signal }）で止めた。書きかけのバックアップは消した（{ $file }）
out-backup-done = バックアップを取った: { $file }（{ $size } bytes）
out-signal-unavailable = 止める合図を受けられない: { $error }

# api
out-api-path = path は / で始める（/api/pages など）: { $path }
out-api-field = --field は 名=値 の形で書く: { $field }
out-api-refused = 置き場が { $status } { $kind } を返した: { $method } { $path }

# page と file の両方（一覧・消す前の確かめ・並べる時の区切り）
out-list-refused = 置き場が一覧を返さなかった
out-more = 続きがある（次のページは、同じ命令に --next-token { $token } を付けて打つ）
out-delete-confirm-hint = 消すには、同じ命令に --yes を付ける
out-list-separator = ・

# page
out-page-list-empty = 合うページは無い
out-page-name-usage = ページの URL か <project>/<key>/<種類>-<番号> を書く: { $page }
out-page-reply-refused = 返事の状態を書けない: { $url }
out-page-view-refused = ページを読めない: { $url }
out-page-put-refused = 置き場がページを受け取らなかった
out-page-delete-usage = 消すページの URL か、--project <名> [--key <KEY> [--kind <種類>]] を書く
out-page-delete-none = 置き場に、消すページは無い
out-page-delete-confirm = 消すページ（{ $n } 枚。戻せない。まだ消していない）:
out-page-delete-done = 消した（{ $n } 枚）:
out-page-delete-refused = 置き場がページを消さなかった
out-page-watch-refused = 置き場が新着を流さなかった

# file
out-file-list-empty = 合う file は無い
out-file-name-usage = file の URL か <project>/<key>/files/<語>-<番号>.<拡張子> を書く: { $file }
out-file-view-binary = 画像と PDF の中身は端末に出さない。-o <file> で file に書くか、pipe でつなぐ
out-file-view-refused = file を読めない: { $url }
out-file-put-name = --name は <語>.<拡張子>。語は英小文字・数字・- _ で 64 字まで（英小文字か数字で始まる）: { $name }
out-file-put-no-extension = file の名に拡張子が無い。--name <語>.<拡張子> で名を付ける: { $file }
out-file-put-type = .{ $ext } は置けない（置けるのは { $types }）
out-file-put-empty = file が空: { $file }
out-file-put-too-large = file が大きすぎる（{ $size } bytes。1 つ { $mib } MiB まで）: { $file }
out-file-put-mismatch = 中身が .{ $ext } の形でない: { $file }
out-file-put-exif = 注意: この JPEG には EXIF があり、写した場所（位置情報）が入っているかもしれない。消すなら、exiftool -all= などで消してから置く: { $file }
out-file-put-secret = 秘密（token・鍵）の形の字が { $lines } 行目にあるので、置かない（何も送っていない）。消してから置き直す。わざと置くなら --allow-secret を付ける: { $file }
out-file-put-secret-allowed = 注意: 秘密（token・鍵）の形の字が { $lines } 行目にあるが、--allow-secret が付いているので置く: { $file }
out-file-put-unreviewed = 画像と PDF は、置く前に人が中身を見る（何も送っていない）。その file を開いて（メンバーなら Read tool で）、token・鍵・個人の情報・ほかの人の画面・この Mac の path（home の folder の名など）が写っていないかを確かめ、--reviewed を付けて打ち直す: { $file }
out-file-put-refused = 置き場が file を受け取らなかった
out-file-delete-usage = 消す file の URL か、--project <名> [--key <KEY> [--name <語>.<拡張子>]] を書く
out-file-delete-name = --name は <語>.<拡張子>: { $name }
out-file-delete-none = 置き場に、消す file は無い
out-file-delete-confirm = 消す file（{ $n } 個。戻せない。まだ消していない）:
out-file-delete-done = 消した（{ $n } 個）:
out-file-delete-refused = 置き場が file を消さなかった
