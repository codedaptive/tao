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
    assert!(
        output.code == Some(0),
        "{id}: ast-grep failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap_or_else(|error| panic!("{id}: ast-grep output was not UTF-8: {error}"))
}

fn locations(output: &str, id: &str) -> Vec<(String, usize)> {
    output
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            assert!(line.starts_with("::warning "), "{id}: unexpected ast-grep output: {line}");
            let mut file = None;
            let mut line_number = None;
            for field in line["::warning ".len()..].split(',') {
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
        })
        .collect()
}

#[test]
fn paths_1_cases_match_real_ast_grep() {
    let temp = TempFolder::new("paths-1-cases");
    let rules = baseline_rules("paths@1").unwrap();
    assert_eq!(rules.len(), 8, "paths@1");

    for rule in rules {
        let id = rule.id.as_str();
        let cases = rule.embedded_cases.as_ref().unwrap_or_else(|| panic!("{id}: no embedded cases"));
        let yaml = rule.embedded_text.unwrap_or_else(|| panic!("{id}: no embedded YAML"));
        let row = temp.0.join(id);
        let failing_folder = row.join("failing");
        let passing_folder = row.join("passing");
        let yaml_path = row.join("rule.yml");
        fs::create_dir_all(&row).unwrap();
        fs::write(&yaml_path, yaml).unwrap();
        write_cases(&failing_folder, &cases.failing);
        write_cases(&passing_folder, &cases.passing);

        let failing_files: Vec<&str> = cases.failing.iter().map(|case| case.path.as_str()).collect();
        let failing_output = scan(&yaml_path, &failing_folder, &failing_files, id);
        let failing_locations = locations(&failing_output, id);
        assert_eq!(failing_locations.len(), 1, "{id}: failing case output: {failing_output:?}");
        assert_eq!(failing_locations[0].0, cases.expected.path, "{id}: failing case path");
        assert_eq!(failing_locations[0].1, cases.expected.line, "{id}: failing case line");

        let covered: Vec<&CaseFile> = cases
            .passing
            .iter()
            .filter(|case| rule.scope.matches(&RelPath::new(&case.path)))
            .collect();
        assert!(!covered.is_empty(), "{id}: no passing file is in scope");
        let passing_files: Vec<&str> = covered.iter().map(|case| case.path.as_str()).collect();
        let passing_output = scan(&yaml_path, &passing_folder, &passing_files, id);
        assert!(locations(&passing_output, id).is_empty(), "{id}: passing case output: {passing_output:?}");
    }
}
