use assert_cmd::prelude::*;
use httpmock::prelude::*;
use predicates::prelude::*;
use std::process::Command;

#[test]
fn headless_send_outputs_json() {
    let server = MockServer::start();

    let mock = server.mock(|when, then| {
        when.method(GET).path("/test");
        then.status(200)
            .header("content-type", "application/json")
            .body(r#"{"message":"ok"}"#);
    });

    let mut cmd = Command::cargo_bin("the-courier").unwrap();
    cmd.arg("--headless")
        .arg("send")
        .arg("--url")
        .arg(server.url("/test"));

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("\"status_code\": 200"))
        .stdout(predicate::str::contains("\"url\": \""));

    mock.assert();
}
