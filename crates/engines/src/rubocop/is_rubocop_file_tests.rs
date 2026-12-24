// codechi:test zut
use super::is_rubocop_file;
use std::path::Path;

#[test]
fn is_rubocop_file_cases() {
    let rows = [
        ("a.rb", true),
        ("t.rake", true),
        ("x.gemspec", true),
        ("config.ru", true),
        ("Gemfile", true),
        ("Rakefile", true),
        ("README.md", false),
        ("gemfile", false),
        ("A.RB", false),
        ("rakefile", false),
    ];
    let mut failed = Vec::new();
    for (file, expected) in rows {
        if is_rubocop_file(Path::new(file)) != expected { failed.push(file); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
