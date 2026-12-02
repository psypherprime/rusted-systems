use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn runs() {
    assert!(true);
}

#[test]
fn rusted_systems() {
    let mut cmd = Command::cargo_bin("rusted-systems").unwrap();
    cmd.assert().success().stdout("Hello\n");
}

#[test]
fn true_ok() {
    let mut cmd = Command::cargo_bin("true").unwrap();
    cmd.assert().success();
}

#[test]
fn false_not_ok() {
    let mut cmd = Command::cargo_bin("false").unwrap();
    cmd.assert().failure();
}

#[test]
fn dies_echo_no_args() {
    let mut cmd = Command::cargo_bin("echo").unwrap();
    cmd.assert()
        .failure()
        .stderr(predicates::str::contains("Usage"));
}

#[test]
fn echo_runs() {
    let mut cmd = Command::cargo_bin("echo").unwrap();
    cmd.arg("runs").assert().success();
}