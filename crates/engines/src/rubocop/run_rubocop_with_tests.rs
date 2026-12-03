//! ZUT for run_rubocop_with.rs: each step's stop, the commands run (their arguments and environment) and the check
//! run's count, on a fake host and a fake reader answering each row of the table in run_rubocop_with_rows.rs.

use super::run_rubocop_with_rows::{rows, rule_text, Row, FOLDER, TODO, TODO_TEXT};
use super::{run_rubocop_with, RUBOCOP};
use crate::host::Host;
use procio::{Cmd, Output};
use rules::RuleFile;
use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::path::Path;

/// The check each row runs: its own when its first command names one, else Lint/UselessAssignment.
fn check_of(row: &Row) -> String {
    row.commands.first().and_then(|args| args.iter().find_map(|arg| arg.strip_prefix("--only="))).unwrap_or("Lint/UselessAssignment").to_string()
}

#[test]
fn run_rubocop_with_runs_the_check_then_the_probes_and_stops_at_the_first_that_decides() {
    let mut failed = Vec::new();
    for row in rows() {
        let result = std::panic::catch_unwind(|| {
            let folder = Path::new(FOLDER);
            let options = folder.join(".rubocop");
            let file = RuleFile::parse(&rule_text(&check_of(&row), row.rule), folder).unwrap();
            let seen = RefCell::new(Vec::new());
            let run = |cmd: &Cmd| {
                seen.borrow_mut().push(cmd.clone());
                let has = |word: &str| cmd.args.iter().any(|arg| arg.to_string_lossy().starts_with(word));
                let at = if has("--only=") { 0 } else if has("--debug") { 1 } else if has("--list-target-files") { 3 } else { 2 };
                let (code, stdout, stderr) = row.answers[at];
                Ok(Output { code: Some(code), stdout: stdout.to_vec(), stderr: stderr.to_vec() })
            };
            let on_path = |_: &str| -> bool { panic!("run_rubocop_with looks nothing up on PATH") };
            let raw_chars = Cell::new(None);
            let host = Host { run: &run, on_path: &on_path, raw_chars: &raw_chars, base: None };
            let read = |path: &Path| match path.to_str() {
                _ if path == options => row.dot_rubocop.map(str::to_string),
                Some(TODO) => Some(TODO_TEXT.to_string()),
                other => panic!("read {other:?}"),
            };
            assert_eq!(run_rubocop_with(&read, &RUBOCOP, &file.rules[0], folder, &host), row.want, "{}", row.name);
            let commands = seen.into_inner();
            let got: Vec<Vec<String>> = commands.iter().map(|cmd| cmd.args.iter().map(|arg| arg.to_string_lossy().into_owned()).collect()).collect();
            assert_eq!(got, row.commands, "{}", row.name);
            for cmd in &commands {
                assert_eq!((cmd.program.to_str(), cmd.cwd.as_deref()), (Some("rubocop"), Some(folder)), "{}", row.name);
                assert!(cmd.env.contains(&(OsString::from("RUBOCOP_OPTS"), OsString::new())), "{}", row.name);
                assert!(cmd.env.contains(&(OsString::from("HTTPS_PROXY"), OsString::from("http://127.0.0.1:9"))), "{}", row.name);
            }
            assert_eq!(raw_chars.get(), row.chars, "{}", row.name);
        });
        if result.is_err() { failed.push(row.name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
