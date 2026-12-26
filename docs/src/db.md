# DB の作り

置き場の DB（SQLite の file 1 つ。置き場所は [動かす](run.md) の表の「DB」）の表・列・一意と索引と、表どうしの結びは、1 枚のページ **[DB の作り（表と結びの図）](figures/db.html)** にまとめている。想定読者: migration の SQL を変更する人、DB の [バックアップ](run.md#db-のバックアップを取る) を `sqlite3` で調べる人。

- **ページでできること**: 表どうしの結びの図（ERD）で表を押すと、その列と結びが出る。結びをたどる・名で探す・拡大と縮小・明るい色と暗い色の切り替えもできる。下の表ごとのパネル（`pages`・`pages_fts`・`removed`・`files`・`files_removed`・`file_shrinks`・`senders`・`page_targets`・ほかの表）に、列の表と、主キー・一意・索引と、書く所・読む所がある。
- **ページの作り**: 本の外の 1 枚で、左の目次と上の帯は無い（本へは、ブラウザで戻る）。本文は日本語で、英語の本からは英語のページが開く。図の操作の言葉は英語。本の検索でも、ページの中の字を引ける。
- **元と試験**: ページの元は `docs/figures/` の `db.ja.archify.md`・`db.en.archify.md`（[Archify](https://github.com/tt-a1i/archify) の explainer の Markdown）と、ERD の `db-erd.ja.json`・`db-erd.en.json`。`crates/server/tests/schema_doc.rs` が、この元と、移行を当てた本物の DB を突き合わせる。表や列を変えたら、同じ PR で元を直し、ページを描き直す（[開発](development.md) の「DB のページを描き直す」）。
