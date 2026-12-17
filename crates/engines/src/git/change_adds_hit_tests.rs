// codechi:test rit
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
    let rows = [
        ("docs/a.md", vec!["^version: "], lines.clone(), vec![]),
        ("docs/a.md", vec!["^#+ "], lines.clone(), vec![missing(Some(3))]),
        ("docs/a.md", vec!["^version: ", "^#+ "], lines, vec![missing(Some(3))]),
        ("docs/a.md", vec!["^#+ "], vec![], vec![missing(None)]),
        ("docs/a.txt", vec!["^#+ "], vec![], vec![]),
        ("src/a.md", vec!["^#+ "], vec![], vec![]),
    ];
    for (path, adds, added, expected) in rows {
        let params = json!({"changed": ["**/*.md"], "adds": adds});
        let ca = read_change_adds(params.as_object().unwrap()).unwrap();
        let files = [(RelPath::new(path), added)];
        assert_eq!(change_adds_hit(&rule, &ca, &files), expected, "{params}: {files:?}");
    }
}
