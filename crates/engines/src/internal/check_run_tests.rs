// codechi:test zut
//! ZUT for check_run.rs: the characters a check run printed, counted into the host, and runs that gave no output
//! leaving the count alone. The host is a fake; nothing runs.

use crate::check_run::check_run;
use crate::host::Host;
use crate::types::Stop;
use procio::{Cmd, Output, ProcError};
use rules::{Engine, Rule};
use std::cell::Cell;
use std::io;

fn counted(
    start: Option<usize>,
    answer: impl Fn() -> Result<Output, ProcError>,
) -> (Result<Output, Stop>, Option<usize>) {
    let run = |_: &Cmd| answer();
    let on_path = |_: &str| -> bool { panic!("check_run looks nothing up on PATH") };
    let raw_chars = Cell::new(start);
    let host = Host {
        ports: crate::fake_ports::fake_ports(),
        run: &run, on_path: &on_path, raw_chars: &raw_chars,
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let rule = Rule::new("line", Engine::Markdownlint, "MD013");
    let got = check_run(&Cmd::new("markdownlint-cli2"), &host, &rule);
    (got, raw_chars.get())
}

fn output(code: Option<i32>, stdout: &[u8], stderr: &[u8]) -> Output {
    Output { code, stdout: stdout.to_vec(), stderr: stderr.to_vec() }
}

#[test]
fn only_answering_records_and_stderr_count_and_output_comes_back_unchanged() {
    let out = output(Some(1), br#"[{"ruleNames":["MD013"]}]"#, b"warn\n");
    let (got, chars) = counted(None, || Ok(out.clone()));
    assert_eq!(got, Ok(output(Some(1), br#"[{"ruleNames":["MD013"]}]"#, b"warn\n")));
    assert_eq!(chars, Some(28));
}

#[test]
fn a_non_ascii_character_counts_once() {
    let (_, chars) = counted(None, || {
        Ok(output(Some(0), r#"[{"ruleNames":["MD013"],"x":"é"}]"#.as_bytes(), "é→".as_bytes()))
    });
    assert_eq!(chars, Some(33));
}

#[test]
fn an_invalid_utf8_byte_counts_once() {
    let (got, chars) = counted(None, || Ok(output(Some(2), b"[]", b"!\xff")));
    assert_eq!(got, Ok(output(Some(2), b"[]", b"!\xff")));
    assert_eq!(chars, Some(2));
}

#[test]
fn empty_output_counts_zero() {
    let (_, chars) = counted(None, || Ok(output(Some(0), b"", b"")));
    assert_eq!(chars, Some(0));
}

#[test]
fn a_program_not_found_leaves_the_count_and_is_not_available() {
    let (got, chars) = counted(None, || Err(ProcError::NotFound { program: "ruff".into() }));
    assert_eq!(got, Err(Stop::NotOnPath { program: "ruff".to_string() }));
    assert_eq!(chars, None);
}

#[test]
fn a_program_that_could_not_run_leaves_the_count_and_failed() {
    let (got, chars) = counted(Some(7), || {
        Err(ProcError::Spawn { program: "ruff".into(), io: io::Error::other("permission denied") })
    });
    assert_eq!(got, Err(Stop::Failed { code: None, stderr: "ruff: could not run: permission denied".to_string() }));
    assert_eq!(chars, Some(7));
}

#[test]
fn an_unanswered_record_is_not_counted() {
    let (_, chars) = counted(None, || Ok(output(Some(1), br#"[{"ruleNames":["MD009"]}]"#, b"warn")));
    assert_eq!(chars, Some(4));
}
