// codechi:test zit
use rules::{baseline_rules, RelPath};
use std::fs;

mod common;
use common::{scan, write_cases, Exit, TempFolder};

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
        assert_eq!(locations(&scan(&yaml, &failing, &failing_files, set, Exit::ZeroOrOneWithOutput), set), vec![("Worker.swift".to_string(), 3)], "{set}");

        let covered: Vec<&str> = cases.passing.iter().filter(|case| rule.scope.matches(&RelPath::new(&case.path)))
            .map(|case| case.path.as_str()).collect();
        assert!(covered.contains(&"Package.swift"), "{set}");
        assert!(locations(&scan(&yaml, &passing, &covered, set, Exit::ZeroOrOneWithOutput), set).is_empty(), "{set}");

        fs::write(passing.join("Directives.swift"), "let a = 1\n// swift-tools-version:5.9\n//swift-tools-version:5.9\nlet b = 2\n// swift-format-ignore\n//swift-format-ignore\n// swift-format-ignore-file\nlet c = 3\n// keep this short\nlet d = 4\n").unwrap();
        assert_eq!(locations(&scan(&yaml, &passing, &["Directives.swift"], set, Exit::ZeroOrOneWithOutput), set), vec![("Directives.swift".to_string(), 9)], "{set}");
    }
}
