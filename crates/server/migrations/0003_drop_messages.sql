-- メッセージの記録の表（0002）を外す（artifact-shelf 1.0.0）。メッセージの記録は pagetray に残し、この置き場は持たない。
-- 0001・0002 は出した物なので替えない（checksum が変わると、動いている DB を sqlx の移行が断る）。索引を先に、表を後に消す。
-- 記録が指していた送り手（senders）の行は消さない（足すだけの表。ページと file の送り手と同じ表）。
drop index messages_sent;
drop table messages;
