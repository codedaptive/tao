// codechi:test zit
use rules::{baseline_rules, CaseFile, RelPath};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

struct TempFolder(PathBuf);

impl TempFolder {
    fn new(tag: &str) -> TempFolder {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!("cctao-rules-zit-{}-{}-{}", std::process::id(), nanos, tag));
        fs::create_dir_all(&path).unwrap();
        TempFolder(path)
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn write_cases(folder: &Path, cases: &[CaseFile]) {
    for case in cases {
        let path = folder.join(&case.path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, case.text).unwrap();
    }
}

fn scan(rule: &Path, folder: &Path, files: &[&str], id: &str) -> String {
    let mut cmd = procio::Cmd::new("ast-grep");
    cmd.args = vec!["scan".into(), "--rule".into(), rule.into(), "--format".into(), "github".into()];
    cmd.args.extend(files.iter().map(std::ffi::OsString::from));
    cmd.cwd = Some(folder.to_path_buf());
    let output = procio::run(&cmd, &host::SystemClock::default()).unwrap_or_else(|error| panic!("{id}: could not start ast-grep: {error}"));
    assert!(output.code == Some(0) || (output.code == Some(1) && !output.stdout.is_empty()), "{id}: ast-grep failed: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap_or_else(|error| panic!("{id}: ast-grep output was not UTF-8: {error}"))
}

fn locations(output: &str, id: &str) -> Vec<(String, usize)> {
    output.lines().filter(|line| !line.is_empty()).map(|line| {
        let fields = line.strip_prefix("::warning ").or_else(|| line.strip_prefix("::error "))
            .unwrap_or_else(|| panic!("{id}: unexpected ast-grep output: {line}"));
        let mut file = None;
        let mut line_number = None;
        for field in fields.split(',') {
            if let Some(value) = field.strip_prefix("file=") {
                file = Some(value.to_string());
            }
            if let Some(value) = field.strip_prefix("line=") {
                line_number = Some(value.parse::<usize>().unwrap());
            }
        }
        (
            file.unwrap_or_else(|| panic!("{id}: ast-grep output has no file: {line}")),
            line_number.unwrap_or_else(|| panic!("{id}: ast-grep output has no line: {line}")),
        )
    }).collect()
}

#[test]
fn swift_directives_cases_match_real_ast_grep() {
    let temp = TempFolder::new("swift-directives");
    for set in ["standard@5", "standard@6", "comments@4", "comments@5"] {
        let rules = baseline_rules(set).unwrap_or_else(|p| panic!("{set}: {p:?}"));
        let rule = rules.iter().find(|rule| rule.id == "tm-change-adds-comment-swift").unwrap();
        let cases = rule.embedded_cases.as_ref().unwrap();
        let row = temp.0.join(set);
        let failing = row.join("failing");
        let passing = row.join("passing");
        let yaml = row.join("rule.yml");
        fs::create_dir_all(&row).unwrap();
        fs::write(&yaml, rule.embedded_text.unwrap()).unwrap();
        write_cases(&failing, &cases.failing);
        write_cases(&passing, &cases.passing);

        let failing_files: Vec<&str> = cases.failing.iter().map(|case| case.path.as_str()).collect();
        assert_eq!(cases.expected.path, "Worker.swift", "{set}");
        assert_eq!(cases.expected.line, 3, "{set}");
        assert_eq!(locations(&scan(&yaml, &failing, &failing_files, set), set), vec![("Worker.swift".to_string(), 3)], "{set}");

        let covered: Vec<&str> = cases.passing.iter().filter(|case| rule.scope.matches(&RelPath::new(&case.path)))
            .map(|case| case.path.as_str()).collect();
        assert!(covered.contains(&"Package.swift"), "{set}");
        assert!(locations(&scan(&yaml, &passing, &covered, set), set).is_empty(), "{set}");

        fs::write(passing.join("Directives.swift"), "let a = 1\n// swift-tools-version:5.9\n//swift-tools-version:5.9\nlet b = 2\n// swift-format-ignore\n//swift-format-ignore\n// swift-format-ignore-file\nlet c = 3\n// keep this short\nlet d = 4\n").unwrap();
        assert_eq!(locations(&scan(&yaml, &passing, &["Directives.swift"], set), set), vec![("Directives.swift".to_string(), 9)], "{set}");
    }
}
