-- 置いて日のたった画像（png・jpg）を、置き場が WebP に縮める（2.3.0。t-qka5）。列の意味は docs/src/db.md。
--
-- 縮めた file は、files の body・size・sha256・type が縮めた物になり、元の大きさ・SHA-256・type を file_shrinks に残す
-- （元の中身は残さない。戻すのは、縮める前のバックアップから `artifact-shelf-server unshrink`）。名（name・ext）と番号と URL は替えない。
-- 縮めずに二度と見ない file（大きすぎる・動く png・縮めても小さくならない・子が 2 度落ちた・書き戻した）も、訳を file_shrinks に残す。
-- files に列を足さず別の表にするのは、足した列が body（大きな blob）の後ろに並び、一覧の読みが body を読み通すことになるため。
-- 足すだけだが、この移行を当てた DB は 2.2.x の image では開けない（後のバージョンの移行として断る）。戻すのは、当てる前の写しから。
create table file_shrinks(
  file_id         integer primary key references files(id) on delete cascade on update restrict,
  shrunk_at       text,      -- 縮めた時刻（UTC・ミリ秒まで・24 字）。飛ばした行は空
  original_size   integer,   -- 縮める前の byte の数（取り込みで分からなければ空）
  original_sha256 text,      -- 縮める前の SHA-256（同じ）
  original_type   text,      -- 縮める前の Content-Type（同じ）
  skip            text,      -- 縮めずに二度と見ない訳（large・animated・bigger・failed・restored）。縮めた行は空
  check ((shrunk_at is null) <> (skip is null))
) strict;
-- 縮めの候補（png・jpg）を、置いた時刻の順に引く。件数と大きさの合計も、この索引だけで引ける（body を読まない）。
create index files_shrinkable on files(created_at, size) where ext in ('png', 'jpg', 'jpeg');
