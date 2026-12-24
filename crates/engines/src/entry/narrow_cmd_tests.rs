// codechi:test zut
use super::entry_cmd_tests::fake_entry;
use super::{entry_cmd, narrow_cmd, Entry, Narrow, Params, Pick};
use rules::RelPath;
use std::ffi::{OsStr, OsString};
use std::path::Path;

const FOLDER: &str = "/no/such/engines-zut-folder";

fn entry(narrow: Narrow, after: &'static [&'static str]) -> Entry {
    Entry {
        engine: rules::Engine::Ruff,
        narrow,
        after,
        ..fake_entry(Pick::Arg("--select="), Params::Args(&[]), None)
    }
}

#[test]
fn narrow_cmd_cases() {
    let dot = Narrow::Paths { whole: &["."], flags: &["--force-exclude"] };
    let cwd = Narrow::Paths { whole: &[], flags: &["--force-exclude"] };
    let not_tail = Narrow::Paths { whole: &["src"], flags: &[] };
    let unchanged: &[&str] = &["check", "--select=E711", "."];
    let narrowed: &[&str] = &["check", "--select=E711", "--force-exclude"];
    let cases: [(&str, Entry, &[&str], &[&str], &[&str]); 10] = [
        ("whole longer than argv", entry(Narrow::Paths { whole: &["a", "b", "c", "."], flags: &[] }, &["."]), &["src/a.py"], unchanged, &[]),
        ("whole `.` replaced by the flags and the files' folders, `.` holding `src`", entry(dot, &["."]), &["src/a.py", "b.pyi"], narrowed, &["."]),
        ("option-like folder names as operands", entry(dot, &["."]), &["--fix/inside.py", "-x/a.py"], narrowed, &["./--fix", "./-x"]),
        ("no whole: flags and the file's folder appended", entry(cwd, &[]), &["src/a.py"], narrowed, &["./src"]),
        ("a path the engine does not check gives no folder", entry(dot, &["."]), &["README.md", "src/a.py"], narrowed, &["./src"]),
        ("no path the engine is given: unchanged", entry(dot, &["."]), &["README.md"], unchanged, &[]),
        ("whole not the command's tail: unchanged", entry(not_tail, &["."]), &["src/a.py"], unchanged, &[]),
        ("Cannot: unchanged", entry(Narrow::Cannot, &["."]), &["src/a.py"], unchanged, &[]),
        ("Flow: unchanged", entry(Narrow::Flow, &["."]), &["src/a.py"], unchanged, &[]),
        ("empty only: unchanged", entry(dot, &["."]), &[], unchanged, &[]),
    ];
    for (label, entry, only, expected, operands) in cases {
        let only: Vec<RelPath> = only.iter().map(|path| RelPath::new(path)).collect();
        let cmd = entry_cmd(&entry, OsStr::new("E711"), &[], None, Path::new(FOLDER), crate::fake_ports::fake_ports());
        let (got, paths) = narrow_cmd(&entry, cmd, Path::new(FOLDER), &only, crate::fake_ports::fake_ports().files);
        assert_eq!(got.args, expected.iter().map(OsString::from).collect::<Vec<_>>(), "{label}");
        assert_eq!(paths, operands.iter().map(OsString::from).collect::<Vec<_>>(), "{label}");
    }
}
