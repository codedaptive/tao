// codechi:test zut
use crate::dart::dart_reads;
use crate::fake_top::FAKE_TOP;
use crate::reads_at::ReadsAt;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use rules::RuleFile;
use std::collections::BTreeSet;
use std::path::Path;

#[test]
fn dart_reads_failed_look_at_pubspec() {
    let root = Path::new(FAKE_TOP);
    let folder = root.join("lib");
    let fs = FakeFiles::new()
        .with_folder(&folder)
        .with_file(root.join("pubspec.yaml"), "name: test\n")
        .with_failing_call(FilesOp::ReadInfo, 1, FileError::Other("permission denied".into()));
    let rule_file = RuleFile::parse(
        "version = 1\n[[rule]]\nid = \"dart-rule\"\nengine = \"dart\"\ncheck = \"unused_local_variable\"\nfix = \"Fix the diagnostic.\"\n",
        Path::new("."),
    ).unwrap();
    let at = ReadsAt {
        folder: &folder, top: root, files: &[], fs: &fs, env: &|_| None,
    };
    assert!(dart_reads(&rule_file.rules[0], &at).is_empty());
}

#[test]
fn dart_reads_cases() {
    let rows: &[(&str, &[(&str, &str)], &[&str])] = &[
        ("no_pubspec", &[("analysis_options.yaml", "include: base.yaml\n")], &[]),
        ("pubspec_only", &[("pubspec.yaml", "name: test\n")], &["pubspec.yaml"]),
        (
            "included_options",
            &[("pubspec.yaml", "name: test\n"), ("analysis_options.yaml", "include: base.yaml\n"), ("base.yaml", "{}\n")],
            &["pubspec.yaml", "analysis_options.yaml", "base.yaml"],
        ),
        (
            "nested_options",
            &[("pubspec.yaml", "name: test\n"), ("analysis_options.yaml", "{}\n"), ("lib/nested/analysis_options.yaml", "{}\n")],
            &["pubspec.yaml", "analysis_options.yaml", "lib/nested/analysis_options.yaml"],
        ),
        (
            "options_stop",
            &[("pubspec.yaml", "name: test\n"), ("analysis_options.yaml", "include: missing.yaml\n")],
            &[],
        ),
    ];
    let rule_file = RuleFile::parse(
        "version = 1\n[[rule]]\nid = \"dart-rule\"\nengine = \"dart\"\ncheck = \"unused_local_variable\"\nfix = \"Fix the diagnostic.\"\n",
        std::path::Path::new("."),
    ).unwrap();
    let mut failures = Vec::new();
    for &(name, files, expected) in rows {
        let result = std::panic::catch_unwind(|| {
            let root = Path::new(FAKE_TOP);
            let folder = root.join("lib");
            let mut fs = FakeFiles::new().with_folder(&folder);
            for &(path, text) in files {
                fs = fs.with_file(root.join(path), text);
            }
            let at = ReadsAt {
                folder: &folder, top: root, files: &[], fs: &fs, env: &|_| None,
            };
            let actual: BTreeSet<_> = dart_reads(&rule_file.rules[0], &at).into_iter().collect();
            let expected: BTreeSet<_> = expected.iter().map(|path| root.join(path)).collect();
            assert_eq!(actual, expected, "{name}");
        });
        if result.is_err() {
            eprintln!("{name}: FAILED");
            failures.push(name);
        } else {
            eprintln!("{name}: passed");
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
