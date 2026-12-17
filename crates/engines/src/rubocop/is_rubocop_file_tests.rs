// codechi:test zut
use super::is_rubocop_file;
use std::path::Path;

#[test]
fn is_rubocop_file_cases() {
    for (file, expected) in [
        ("a.rb", true),
        ("t.rake", true),
        ("x.gemspec", true),
        ("config.ru", true),
        ("Gemfile", true),
        ("Rakefile", true),
        ("README.md", false),
    ] {
        assert_eq!(is_rubocop_file(Path::new(file)), expected, "{file}");
    }
}
