use std::process::Command;

use assert_cmd::{assert::OutputAssertExt, cargo::CommandCargoExt};

#[test]
fn work() {
    let mut cmd = Command::cargo_bin("hello").unwrap();
    // let res = cmd.output();
    // assert!(res.is_ok());
    cmd.assert().success();
}

// #[test]
// fn true_ok() {
//     let mut cmd = Command::cargo_bin("true").unwrap();
//     cmd.assert().success();
// }
