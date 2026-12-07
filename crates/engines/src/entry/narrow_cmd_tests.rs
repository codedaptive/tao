//! ZUT for narrow_cmd.rs: the argv of the fake entry (`lint check --select=E711 .`, a ruff entry) under each way of
//! narrowing, with `only` written by hand under a folder that does not exist, so no entry is a folder on disk.
//! Nothing runs.

use super::entry_cmd_tests::fake_entry;
use super::{entry_cmd, narrow_cmd, Entry, Narrow, Params, Pick};
use rules::RelPath;
use std::ffi::{OsStr, OsString};
use std::path::Path;

const FOLDER: &str = "/no/such/engines-zut-folder";

fn entry(narrow: Narrow, after: &'static [&'static str]) -> Entry {
    Entry { narrow, after, ..fake_entry(Pick::Arg("--select="), Params::Args(&[]), None) }
}

#[test]
fn narrow_cmd_cases() {
    let dot = Narrow::Paths { whole: &["."], flags: &["--force-exclude"] };
    let cwd = Narrow::Paths { whole: &[], flags: &["--force-exclude"] };
    let not_tail = Narrow::Paths { whole: &["src"], flags: &[] };
    let unchanged: &[&str] = &["check", "--select=E711", "."];
    let cases: [(&str, Entry, &[&str], &[&str]); 8] = [
        ("whole `.` replaced by the flags and paths", entry(dot, &["."]), &["src/a.py", "b.pyi"], &["check", "--select=E711", "--force-exclude", "src/a.py", "b.pyi"]),
        ("no whole: flags and paths appended", entry(cwd, &[]), &["src/a.py"], &["check", "--select=E711", "--force-exclude", "src/a.py"]),
        ("a path the engine does not check is left out", entry(dot, &["."]), &["README.md", "src/a.py"], &["check", "--select=E711", "--force-exclude", "src/a.py"]),
        ("no path the engine is given: unchanged", entry(dot, &["."]), &["README.md"], unchanged),
        ("whole not the command's tail: unchanged", entry(not_tail, &["."]), &["src/a.py"], unchanged),
        ("Cannot: unchanged", entry(Narrow::Cannot, &["."]), &["src/a.py"], unchanged),
        ("Flow: unchanged", entry(Narrow::Flow, &["."]), &["src/a.py"], unchanged),
        ("empty only: unchanged", entry(dot, &["."]), &[], unchanged),
    ];
    for (label, entry, only, expected) in cases {
        let only: Vec<RelPath> = only.iter().map(|path| RelPath::new(path)).collect();
        let cmd = entry_cmd(&entry, OsStr::new("E711"), &[], None, Path::new(FOLDER));
        let got = narrow_cmd(&entry, cmd, Path::new(FOLDER), &only);
        assert_eq!(got.args, expected.iter().map(OsString::from).collect::<Vec<_>>(), "{label}");
    }
}
