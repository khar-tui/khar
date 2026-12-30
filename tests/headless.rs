use assert_cmd::prelude::*;
use httpmock::prelude::*;
use predicates::prelude::*;
use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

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

#[test]
fn request_hook_mutates_headers() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET).path("/hook").header("x-hook", "mutated");
        then.status(200).body("ok");
    });
    let script = temp_hook_script(
        r#"function on_request(url, headers)
            headers["x-hook"] = "mutated"
        end"#,
    );

    let mut cmd = Command::cargo_bin("the-courier").unwrap();
    cmd.env("HOOK_SCRIPT", &script)
        .arg("--headless")
        .arg("send")
        .arg("--url")
        .arg(server.url("/hook"));

    cmd.assert().success();
    mock.assert();
    fs::remove_file(script).unwrap();
}

#[test]
fn hook_flag_overrides_hook_script_environment() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET).path("/flag-hook").header("x-hook", "flag");
        then.status(200).body("ok");
    });
    let script = temp_hook_script(
        r#"function on_request(url, headers)
            headers["x-hook"] = "flag"
        end"#,
    );

    let mut cmd = Command::cargo_bin("the-courier").unwrap();
    cmd.env("HOOK_SCRIPT", "/definitely/missing/hook.lua")
        .arg("--hook")
        .arg(&script)
        .arg("--headless")
        .arg("send")
        .arg("--url")
        .arg(server.url("/flag-hook"));

    cmd.assert().success();
    mock.assert();
    fs::remove_file(script).unwrap();
}

#[test]
fn request_hook_can_abort_request() {
    let server = MockServer::start();
    let script = temp_hook_script(
        r#"function on_request(url, headers)
            return "blocked by hook"
        end"#,
    );

    let mut cmd = Command::cargo_bin("the-courier").unwrap();
    cmd.env("HOOK_SCRIPT", &script)
        .arg("--headless")
        .arg("send")
        .arg("--url")
        .arg(server.url("/blocked"));

    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("blocked by hook"));
    fs::remove_file(script).unwrap();
}

#[test]
fn response_hook_receives_status_and_body_and_errors_do_not_fail_request() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET).path("/response-hook");
        then.status(202).body("response body");
    });
    let script = temp_hook_script(
        r#"function on_response(status, body)
            error("status=" .. status .. " body=" .. body)
        end"#,
    );

    let mut cmd = Command::cargo_bin("the-courier").unwrap();
    cmd.env("HOOK_SCRIPT", &script)
        .env("RUST_LOG", "error")
        .arg("--headless")
        .arg("send")
        .arg("--url")
        .arg(server.url("/response-hook"));

    cmd.assert()
        .success()
        .stderr(predicate::str::contains("Lua on_response error"))
        .stderr(predicate::str::contains("status=202.0 body=response body"));
    mock.assert();
    fs::remove_file(script).unwrap();
}

fn temp_hook_script(source: &str) -> std::path::PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("courier-hook-{nonce}.lua"));
    fs::write(&path, source).unwrap();
    path
}
