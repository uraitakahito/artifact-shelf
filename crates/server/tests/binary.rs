//! 起こす binary（`artifact-shelf-server`）。`ARTIFACT_SHELF_DB`・`ARTIFACT_SHELF_LISTEN` で起き、castlist の聞く先（`ARTIFACT_SHELF_CASTLIST_URL`）の
//! 形が違えば、DB を開く前に断って止まる（`ARTIFACT_SHELF_CASTLIST_LINK_URL` は 2.0.0 から読まない）。記録・止め方・起きた行・backup は
//! tests/server.rs と tests/runlog.rs（本物の binary を起こす道具は tests/common/server.rs）。

mod common;

use std::process::Command;

use common::server::Server;

const BIN: &str = env!("CARGO_BIN_EXE_artifact-shelf-server");

#[test]
fn it_serves_the_api_from_the_env_settings_and_no_screen() {
    let db = common::temp_db("bin");
    // 画面の link の頭は、2.0.0 で画面と一緒に無くした。形の違う値が書いてあっても、読まずに起きる。
    let server = Server::start_with(&db, &[("ARTIFACT_SHELF_CASTLIST_LINK_URL", "not a url")]);
    let health = server.get("/healthz");
    let screen = server.get("/");
    drop(server);
    common::remove_db(&db);
    assert_eq!(health.status, 200, "{}", health.head);
    assert!(
        health.text().contains(r#""status":"ok""#),
        "{}",
        health.text()
    );
    // 画面は無い（2.0.0 で外した。画面は lightboard が持つ）。
    assert_eq!(screen.status, 404, "{}", screen.head);
    assert!(!screen.text().contains("<title>"), "{}", screen.text());
}

#[test]
fn a_bad_castlist_url_stops_it_before_the_db_is_opened() {
    for (name, value) in [
        ("ARTIFACT_SHELF_CASTLIST_URL", "https://127.0.0.1:8802"),
        ("ARTIFACT_SHELF_CASTLIST_URL", "http://127.0.0.1:8802/api"),
    ] {
        let db = common::temp_db("bin-bad");
        let out = Command::new(BIN)
            .env("ARTIFACT_SHELF_DB", &db)
            // 待ち受ける前に止まるので、port は server に選ばせる（取られる口は無い）。
            .env("ARTIFACT_SHELF_LISTEN", "127.0.0.1:0")
            .env_remove("ARTIFACT_SHELF_CASTLIST_URL")
            .env_remove("ARTIFACT_SHELF_CASTLIST_LINK_URL")
            .env(name, value)
            .output()
            .expect("起こせない");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{name}={value}: {stderr}");
        assert!(stderr.contains(name), "{name}={value}: {stderr}");
        assert!(!db.exists(), "{name}={value}: DB を作った");
        common::remove_db(&db);
    }
}
