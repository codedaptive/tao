// codechi:test zut
use super::left_out;
use rules::{RelPath, RuleFile};
use std::path::Path;

const LIST: &str = include_str!("fixtures/list_stock.txt");

#[test]
fn left_out_names_the_first_stock_file_in_scope_the_check_run_missed() {
    let all = ["Rakefile", "a.rb", "legacy/d.rb", "lib/b.rb"];
    let cases: [(&str, &str, &str, &[&str], &[&str], Option<&str>); 10] = [
        ("blank stock line", "a.rb\n\nlib/b.rb\n", "", &all, &[], None),
        ("all inspected", LIST, "", &all, &[], None),
        ("vendor dropped by the stock list too", LIST, "", &["Rakefile", "a.rb", "legacy/d.rb", "lib/b.rb", "vendor/c.rb"], &[], None),
        ("one left out", LIST, "", &["Rakefile", "a.rb", "lib/b.rb"], &[], Some("legacy/d.rb")),
        ("the first of two left out", LIST, "", &["a.rb", "lib/b.rb"], &[], Some("Rakefile")),
        ("left out outside the rule's paths", LIST, "paths = [\"lib/**\"]\n", &["lib/b.rb"], &[], None),
        ("left out inside the rule's paths", LIST, "paths = [\"lib/**\", \"legacy/**\"]\n", &["lib/b.rb"], &[], Some("legacy/d.rb")),
        ("paths given: files elsewhere are not judged", LIST, "", &["lib/b.rb"], &["lib"], None),
        ("paths given: a file under them left out", LIST, "", &["a.rb"], &["a.rb", "legacy"], Some("legacy/d.rb")),
        ("paths given: li does not cover lib/b.rb", LIST, "", &[], &["li"], None),
    ];
    let mut failed = Vec::new();
    for (name, stock, paths, inspected, only, want) in cases {
        let result = std::panic::catch_unwind(|| {
            let text = format!("version = 1\n[[rule]]\nid = \"r\"\nengine = \"rubocop\"\ncheck = \"Lint/UselessAssignment\"\nfix = \"f\"\n{paths}");
            let file = RuleFile::parse(&text, Path::new("/w/rb")).unwrap();
            let inspected: Vec<RelPath> = inspected.iter().map(|path| RelPath::new(path)).collect();
            let only: Vec<RelPath> = only.iter().map(|path| RelPath::new(path)).collect();
            assert_eq!(left_out(stock, &inspected, &file.rules[0], &only).as_deref(), want, "{name}");
        });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
