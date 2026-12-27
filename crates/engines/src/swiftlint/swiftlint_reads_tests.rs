// codechi:test zut
use super::swiftlint_reads;
use crate::reads_at::ReadsAt;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use rules::{RelPath, RuleFile};
use std::path::{Path, PathBuf};

#[test]
fn swiftlint_reads_cases() {
    let rows: &[(&str, &str, &[&str], &[&str])] = &[
        (
            "", "src/sub/a.swift", &["/repo/.swiftlint.yml", "/repo/pkg/.swiftlint.yml", "/repo/pkg/src/.swiftlint.yml", "/repo/pkg/src/sub/.swiftlint.yml"],
            &["/repo/pkg/.swiftlint.yml", "/repo/pkg/src/.swiftlint.yml", "/repo/pkg/src/sub/.swiftlint.yml"],
        ),
        (
            "", "Sub/Deep/a.swift", &["/repo/pkg/Sub/.swiftlint.yml", "/repo/pkg/Sub/Deep/.swiftlint.yml"],
            &["/repo/pkg/Sub/.swiftlint.yml", "/repo/pkg/Sub/Deep/.swiftlint.yml"],
        ),
        (
            "", "src/sub/a.swift", &["/repo/.swiftlint.yml", "/repo/pkg/src/.swiftlint.yml"],
            &["/repo/pkg/src/.swiftlint.yml"],
        ),
        (
            "params = { max_lines = 100 }", "src/sub/a.swift", &["/repo/pkg/.swiftlint.yml", "/repo/pkg/src/.swiftlint.yml"],
            &["/repo/pkg/.swiftlint.yml"],
        ),
        (
            "params = { max_lines = 100 }", "src/sub/a.swift", &["/repo/pkg/src/.swiftlint.yml"],
            &[],
        ),
        (
            "config = \"own.yml\"", "src/sub/a.swift",
            &["/repo/pkg/own.yml", "/repo/pkg/.swiftlint.yml", "/repo/pkg/src/.swiftlint.yml"],
            &[],
        ),
        (
            "config = \"own.yml\"\nparams = { max_lines = 100 }", "src/sub/a.swift",
            &["/repo/pkg/own.yml", "/repo/pkg/.swiftlint.yml", "/repo/pkg/src/.swiftlint.yml"],
            &[],
        ),
    ];
    let mut failed = Vec::new();
    for &(extra, source, present, want) in rows {
        let text = format!("version = 1\n[[rule]]\nid = \"a\"\nengine = \"swiftlint\"\ncheck = \"file_length\"\nfix = \"f\"\n{extra}");
        let rule = &RuleFile::parse(&text, Path::new(".")).unwrap().rules[0];
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"),
            top: Path::new("/repo"),
            files: &[RelPath::new(source)],
            fs: &present.iter().fold(FakeFiles::new(), |fs, path| fs.with_file(path, "")),
            env: &|_| None,
        };
        let got = swiftlint_reads(rule, &at);
        let expected = Ok(want.iter().map(PathBuf::from).collect::<Vec<_>>());
        if got != expected {
            eprintln!("{source} {extra:?} {present:?}: got {got:?}, expected {expected:?}");
            failed.push((source, extra, present));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn swiftlint_reads_unreadable_cases() {
    let own = || FakeFiles::new().with_file("/repo/pkg/.swiftlint.yml", "");
    let mut failed = Vec::new();
    for (name, extra, fs, expected) in [
        (
            "own config permission denied", "params = { max_lines = 100 }",
            own().with_failing_call(FilesOp::ReadText, 2, FileError::Other("permission denied".into())),
            Err(format!("{}: cctao cannot read it: permission denied; exceptions go in the rule file", Path::new("/repo/pkg").join(".swiftlint.yml").display())),
        ),
        (
            "nested config permission denied", "",
            own().with_file("/repo/pkg/src/.swiftlint.yml", "")
                .with_failing_call(FilesOp::ReadText, 4, FileError::Other("permission denied".into())),
            Err(format!("{}: cctao cannot read it: permission denied; exceptions go in the rule file", Path::new("/repo/pkg").join("src").join(".swiftlint.yml").display())),
        ),
        (
            "nested config not a file", "",
            own().with_folder("/repo/pkg/src/.swiftlint.yml"),
            Ok(vec![PathBuf::from("/repo/pkg/.swiftlint.yml")]),
        ),
        (
            "non-UTF-8 nested config", "",
            own().with_file("/repo/pkg/src/.swiftlint.yml", b"\xff\xfe"),
            Err(format!("{}: cctao cannot read it: not UTF-8 text; exceptions go in the rule file", Path::new("/repo/pkg").join("src").join(".swiftlint.yml").display())),
        ),
    ] {
        let text = format!("version = 1\n[[rule]]\nid = \"a\"\nengine = \"swiftlint\"\ncheck = \"file_length\"\nfix = \"f\"\n{extra}");
        let rule = &RuleFile::parse(&text, Path::new(".")).unwrap().rules[0];
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"),
            top: Path::new("/repo"),
            files: &[RelPath::new("src/a.swift")],
            fs: &fs,
            env: &|_| None,
        };
        let got = swiftlint_reads(rule, &at);
        if got != expected {
            eprintln!("{name}: got {got:?}, expected {expected:?}");
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn swiftlint_reads_nested_unreadable_two_deep() {
    let text = "version = 1\n[[rule]]\nid = \"a\"\nengine = \"swiftlint\"\ncheck = \"file_length\"\nfix = \"f\"\n";
    let rule = &RuleFile::parse(text, Path::new(".")).unwrap().rules[0];
    let at = ReadsAt {
        folder: Path::new("/repo/pkg"),
        top: Path::new("/repo"),
        files: &[RelPath::new("Sources/App/a.swift")],
        fs: &FakeFiles::new().with_file("/repo/pkg/.swiftlint.yml", "")
            .with_file("/repo/pkg/Sources/App/.swiftlint.yml", b"\xff\xfe"),
        env: &|_| None,
    };
    let expected = if cfg!(windows) {
        "/repo/pkg\\Sources\\App\\.swiftlint.yml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/repo/pkg/Sources/App/.swiftlint.yml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(swiftlint_reads(rule, &at), Err(expected.to_string()));
}
