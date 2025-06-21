use std::process::Command;

use assert_cmd::{assert::OutputAssertExt, cargo::CommandCargoExt};

#[test]
fn work() {
    let mut cmd = Command::cargo_bin("false").unwrap();
    cmd.assert().failure();
}
