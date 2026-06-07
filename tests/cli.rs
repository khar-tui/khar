use assert_cmd::prelude::*;
use predicates::prelude::*;
use std::process::Command;

#[test]
fn inspect_command_outputs_item() {
    let mut cmd = Command::cargo_bin("the-courier").unwrap();
    cmd.arg("inspect").arg("--item").arg("env");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Inspect command selected with item=env"));
}

#[test]
fn invalid_subcommand_errors() {
    let mut cmd = Command::cargo_bin("the-courier").unwrap();
    cmd.arg("invalid");

    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("error: unrecognized subcommand"))
        .stdout(predicate::str::is_empty());
}

#[test]
fn missing_subcommand_errors() {
    let mut cmd = Command::cargo_bin("the-courier").unwrap();

    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("Usage: the-courier"));
}
