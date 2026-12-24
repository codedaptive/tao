// codechi:test zut
use super::{change_adds_hit, read_change_adds};
use crate::types::Hit;
use rules::{RelPath, RuleFile};
use serde_json::json;
use std::path::Path;

#[test]
fn change_adds_hit_reports_each_missing_pattern_in_scope() {
    let text = r#"version = 1
[[rule]]
id = "r"
engine = "git"
check = "change_adds"
fix = "f"
paths = ["docs/**"]
"#;
    let rule = RuleFile::parse(text, Path::new("/no/such/engines-zut-git-folder")).unwrap().rules.remove(0);
    let lines = vec![(3, "Title".to_string()), (7, "version: 1".to_string())];
    let missing = |line| Hit {
        path: RelPath::new("docs/a.md"),
        line,
        col: None,
        what: "changed since the base without adding a line matching ^#+ ".into(),
    };
    let file = |path: &str, added| (RelPath::new(path), added);
    let other = |path: &str| Hit {
        path: RelPath::new(path), line: Some(3), col: None,
        what: "changed since the base without adding a line matching TODO".into(),
    };
    let rows = [
        (
            vec![file("docs/b.md", lines.clone()), file("docs/a.md", lines.clone())],
            vec!["^#+ ", "TODO"],
            vec![
                Hit { path: RelPath::new("docs/b.md"), ..missing(Some(3)) }, other("docs/b.md"),
                missing(Some(3)), other("docs/a.md"),
            ],
        ),
        (vec![file("docs/a.md", lines.clone())], vec!["^version: "], vec![]),
        (vec![file("docs/a.md", lines.clone())], vec!["^#+ "], vec![missing(Some(3))]),
        (vec![file("docs/a.md", lines)], vec!["^version: ", "^#+ "], vec![missing(Some(3))]),
        (vec![file("docs/a.md", vec![])], vec!["^#+ "], vec![missing(None)]),
        (vec![file("docs/a.txt", vec![])], vec!["^#+ "], vec![]),
        (vec![file("src/a.md", vec![])], vec!["^#+ "], vec![]),
    ];
    for (files, adds, expected) in rows {
        let params = json!({"changed": ["**/*.md"], "adds": adds});
        let ca = read_change_adds(params.as_object().unwrap()).unwrap();
        assert_eq!(change_adds_hit(&rule, &ca, &files), expected, "{params}: {files:?}");
    }
}
