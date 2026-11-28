# CLI（pagetray）が出す字（日本語）。英語は ../en/main.ftl（同じ鍵と、同じ値の名。試験が突き合わせる）。
# 文は 1 行に書く（鍵 = 文）。help の字を替える時は、試験の写し（tests/fixtures/help/ja/）も一緒に直す。
# 節は大きく 2 つ: help の字（初めの 3 つの節。鍵は、コードが命令の木から機械で作る。src/help.rs）と、
# 出力の字（終わりの節。コードが鍵を字で名指す。src/i18n.rs の text・text_with）。

## help: 命令の説明（help-<命令の道>）と、引数の説明（help-<命令の道>-<引数の id>）。
## いちばん上の命令は help-pagetray で、その引数（どの命令にも付く）は help-<引数の id>。引数の id の `_` は `-` に替える。


help-pagetray = ページの置き場（pagetray）を操作する
help-url = 置き場の URL
help-lang = 言語（無ければ、環境変数 PAGETRAY_LANG・LC_ALL・LC_MESSAGES・LANG から決める。どれも無ければ英語）

help-status = 置き場が生きているかと、サーバーの版を見る
help-status-json = JSON で出す

help-page = ページを探す・読む・置く・消す

help-page-list = ページを絞って探す（新しい順）
help-page-list-project = project の名（`.` は、今いる folder の path から作る）。無ければ、どの project も
help-page-list-key = 課題の Key
help-page-list-kind = 種類（brief・plan・result など）
help-page-list-role = 置いた担当の役割
help-page-list-workspace = 置いた担当の居場所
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
help-file-list-role = 置いた担当の役割
help-file-list-workspace = 置いた担当の居場所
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

help-backup = DB の写し（SQLite の file 1 つ）を取る
help-backup-output = 写しを書く file（置かれたページの本文がみな入る。repo にも CI にも置かない）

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
choice-party-pm = Product Manager（書かない時と同じ）
choice-party-review = レビューの席（レビューの依頼書）
choice-party-tpm = TPM 担当（判定を受けずに上げたレビュー）
choice-verdict-approve = よい
choice-verdict-concerns = 気になる所あり
choice-verdict-reject = 直すべき
choice-verdict-not-assessed = 見られなかった

## 出力の字（stdout・stderr に出す文）。まだ無い（コードに日本語のまま。AI-48 の次の段で、ここへ移す）。
