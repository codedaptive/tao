// codechi:test zit
use crate::dart::dart_reads;
use crate::reads_at::ReadsAt;
use rules::RuleFile;
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

struct TempFolder(PathBuf);

impl TempFolder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("engines-zit-{}-dart-reads-{name}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(fs::canonicalize(path).unwrap())
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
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
            let temp = TempFolder::new(name);
            let root = &temp.0;
            let folder = root.join("lib");
            fs::create_dir(&folder).unwrap();
            for &(path, text) in files {
                let path = root.join(path);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, text).unwrap();
            }
            let at = ReadsAt {
                folder: &folder, top: root, files: &[], read: &|_| None,
                fs: crate::disk_ports::disk_ports().files, env: &|_| None,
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
