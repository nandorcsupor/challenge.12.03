//! Runs the program like a script would and checks its exit code, stdout and stderr.

use std::ffi::OsStr;
use std::path::Path;
use std::process::{Command, Output};
use std::{fs, io};

const HEADER: &str = "type,client,tx,amount\n";

fn run<S: AsRef<OsStr>>(args: &[S]) -> io::Result<Output> {
    Command::new(env!("CARGO_BIN_EXE_payments-engine"))
        .args(args)
        .output()
}

/// Writes `content` to a file and runs the program on it. Every test needs its own file name.
fn run_on(file_name: &str, content: &str) -> io::Result<Output> {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(file_name);
    fs::write(&path, content)?;
    run(&[path])
}

#[track_caller]
fn assert_fails(output: &Output, reason: &str) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(output.stdout.is_empty(), "there must be no balances");
    assert!(stderr.contains(reason), "{stderr}");
}

#[test]
fn no_argument_exits_1() -> io::Result<()> {
    assert_fails(&run::<&str>(&[])?, "usage");
    Ok(())
}

#[test]
fn two_arguments_exit_1() -> io::Result<()> {
    assert_fails(&run(&["one.csv", "two.csv"])?, "usage");
    Ok(())
}

#[test]
fn missing_file_exits_1() -> io::Result<()> {
    assert_fails(&run(&["no-such-file.csv"])?, "no-such-file.csv");
    Ok(())
}

#[test]
fn empty_file_exits_1() -> io::Result<()> {
    assert_fails(&run_on("empty.csv", "")?, "header");
    Ok(())
}

#[test]
fn wrong_header_exits_1() -> io::Result<()> {
    let output = run_on("wrong_header.csv", "Type,client,tx,amount\ndeposit,1,1,5\n")?;
    assert_fails(&output, "header");
    Ok(())
}

#[test]
fn all_rows_malformed_exits_1() -> io::Result<()> {
    let rows = format!("{HEADER}deposit,1,1,100,5\ndeposit,2,2,50,5\n");
    let output = run_on("all_malformed.csv", &rows)?;
    assert_fails(&output, "every row is malformed");
    Ok(())
}

#[test]
fn skipped_rows_are_reported() -> io::Result<()> {
    // Blank lines do not count, so the malformed row is the second one.
    let rows = format!("{HEADER}withdrawal,1,1,5\n\ndeposit,abc,2,5\n");
    let output = run_on("skipped.csv", &rows)?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    assert!(
        stderr.contains("row 1 skipped: the withdrawal is more than"),
        "{stderr}"
    );
    assert!(
        stderr.contains("row 2 skipped: the client \"abc\""),
        "{stderr}"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "client,available,held,total,locked\n1,0.0000,0.0000,0.0000,false\n"
    );
    Ok(())
}
