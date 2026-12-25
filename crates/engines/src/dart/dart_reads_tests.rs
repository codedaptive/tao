// codechi:test zut
use crate::dart::dart_reads;
use crate::fake_top::FAKE_TOP;
use crate::reads_at::ReadsAt;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use rules::RuleFile;
use std::collections::BTreeSet;
use std::path::Path;

type Row<'a> = (&'a str, &'a [(&'a str, &'a str)], Option<(FilesOp, u64)>, Result<&'a [&'a str], &'a str>);

#[test]
fn dart_reads_cases() {
    let rows: &[Row] = &[
        ("no_pubspec", &[("analysis_options.yaml", "include: base.yaml\n")], None, Ok(&[])),
        ("pubspec_only", &[("pubspec.yaml", "name: test\n")], None, Ok(&["pubspec.yaml"])),
        (
            "included_options",
            &[("pubspec.yaml", "name: test\n"), ("analysis_options.yaml", "include: base.yaml\n"), ("base.yaml", "{}\n")],
            None,
            Ok(&["pubspec.yaml", "analysis_options.yaml", "base.yaml"]),
        ),
        (
            "nested_options",
            &[("pubspec.yaml", "name: test\n"), ("analysis_options.yaml", "{}\n"), ("lib/nested/analysis_options.yaml", "{}\n")],
            None,
            Ok(&["pubspec.yaml", "analysis_options.yaml", "lib/nested/analysis_options.yaml"]),
        ),
        (
            "options_stop",
            &[("pubspec.yaml", "name: test\n"), ("analysis_options.yaml", "include: missing.yaml\n")],
            None,
            Err("cannot read the analysis options file /work/missing.yaml: no such file or folder"),
        ),
        (
            "failed_pubspec_look",
            &[("pubspec.yaml", "name: test\n")],
            Some((FilesOp::ReadInfo, 1)),
            Err("/work/lib/pubspec.yaml: cctao cannot read it: permission denied; exceptions go in the rule file"),
        ),
        (
            "unreadable_pubspec",
            &[("pubspec.yaml", "name: test\n")],
            Some((FilesOp::ReadText, 1)),
            Err("/work/pubspec.yaml: cctao cannot read it: permission denied; exceptions go in the rule file"),
        ),
        (
            "unreadable_options",
            &[("pubspec.yaml", "name: test\n"), ("analysis_options.yaml", "{}\n")],
            Some((FilesOp::ReadText, 2)),
            Err("/work/analysis_options.yaml: cctao cannot read it: permission denied; exceptions go in the rule file"),
        ),
    ];
    let rule_file = RuleFile::parse(
        "version = 1\n[[rule]]\nid = \"dart-rule\"\nengine = \"dart\"\ncheck = \"unused_local_variable\"\nfix = \"Fix the diagnostic.\"\n",
        std::path::Path::new("."),
    ).unwrap();
    let mut failures = Vec::new();
    for &(name, files, failing, expected) in rows {
        let result = std::panic::catch_unwind(|| {
            let root = Path::new(FAKE_TOP);
            let folder = root.join("lib");
            let mut fs = FakeFiles::new().with_folder(&folder);
            for &(path, text) in files {
                fs = fs.with_file(root.join(path), text);
            }
            if let Some((op, call)) = failing {
                fs = fs.with_failing_call(op, call, FileError::Other("permission denied".into()));
            }
            let at = ReadsAt {
                folder: &folder, top: root, files: &[], fs: &fs, env: &|_| None,
            };
            let actual = dart_reads(&rule_file.rules[0], &at)
                .map(|paths| paths.into_iter().collect::<BTreeSet<_>>())
                .map_err(|why| why.replace('\\', "/").replace(FAKE_TOP, "/work"));
            let expected = expected
                .map(|paths| paths.iter().map(|path| root.join(path)).collect::<BTreeSet<_>>())
                .map_err(String::from);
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
