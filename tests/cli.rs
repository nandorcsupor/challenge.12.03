//! Runs the program like a script would and checks its exit code, stdout and stderr.

use std::collections::BTreeSet;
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

/// Returns what is wrong with the output of a fixture, or `None` if it is as expected.
fn check_fixture(folder: &Path, case: &str) -> io::Result<Option<String>> {
    let output = run(&[folder.join(format!("{case}.csv"))])?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Ok(Some(format!("{case}: {}\n{stderr}", output.status)));
    }
    let name = format!("{case}.expected.csv");
    let expected = fs::read_to_string(folder.join(&name))
        .map_err(|error| io::Error::new(error.kind(), format!("{name}: {error}")))?;
    let actual = String::from_utf8_lossy(&output.stdout);
    Ok((actual != expected).then(|| format!("{case}:\n{}", diff(&expected, &actual))))
}

/// Lists the lines that differ, with the two lines of a client below each other.
fn diff(expected: &str, actual: &str) -> String {
    let mut lines = Vec::new();
    for (label, text, other) in [("expected", expected, actual), ("got", actual, expected)] {
        for line in text.lines() {
            if !other.lines().any(|other_line| other_line == line) {
                let client = line.split(',').next().and_then(|id| id.parse::<u16>().ok());
                lines.push((client, label, line));
            }
        }
    }
    if lines.is_empty() {
        return "  only the order of the lines or a line break differs".to_owned();
    }
    lines.sort_unstable();
    let lines: Vec<_> = lines
        .iter()
        .map(|(_, label, line)| format!("  {label:<8}  {line}"))
        .collect();
    lines.join("\n")
}

#[test]
fn every_fixture_gives_its_expected_output() -> io::Result<()> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut cases = BTreeSet::new();
    for entry in fs::read_dir(&folder)? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if let Some(case) = name.strip_suffix(".csv") {
            cases.insert(case.trim_end_matches(".expected").to_owned());
        }
    }
    assert!(!cases.is_empty(), "there are no fixtures");

    let mut problems = Vec::new();
    for case in &cases {
        problems.extend(check_fixture(&folder, case)?);
    }
    assert!(problems.is_empty(), "\n\n{}\n", problems.join("\n\n"));
    Ok(())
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
    // Blank lines do not count, so the malformed row is the second one. Nothing else is reported,
    // neither the blank lines nor the ignored amount of the dispute.
    let rows = "withdrawal,1,1,5\n\n  \ndeposit,abc,2,5\ndeposit,1,3,5\ndispute,1,3,7\n";
    let output = run_on("skipped.csv", &format!("{HEADER}{rows}"))?;
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "row 1 skipped: the withdrawal is more than the client has available\n\
         row 2 skipped: the client \"abc\" is not a whole number from 0 to 65535\n"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "client,available,held,total,locked\n1,0.0000,5.0000,5.0000,false\n"
    );
    Ok(())
}
