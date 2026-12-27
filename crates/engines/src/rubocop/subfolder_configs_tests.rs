// codechi:test zut
use super::subfolder_configs;
use rules::{RelPath, RuleFile};
use std::path::{Path, PathBuf};

#[test]
fn subfolder_configs_returns_the_nearest_config_folders_in_scope_once_in_order() {
    let folder = Path::new("/w/rb");
    let text = "version = 1\n[[rule]]\nid = \"r\"\nengine = \"rubocop\"\ncheck = \"Lint/UselessAssignment\"\nfix = \"f\"\npaths = [\"lib/**\", \"app/**\"]\n";
    let file = RuleFile::parse(text, folder).unwrap();
    let configs = ["/w/rb/.rubocop.yml", "/w/rb/lib/.rubocop.yml", "/w/rb/lib/db/.rubocop.yml", "/w/rb/spec/.rubocop.yml"];
    let is_file = |path: &Path| configs.iter().any(|config| path == Path::new(config));
    let cases: [(&str, &[&str], &[&str], &[&str]); 7] = [
        ("own folder", &["lib/a.rb"], &[], &["/w/rb/lib"]),
        ("nearest ancestor", &["lib/db/models/b.rb"], &["lib"], &["/w/rb/lib/db"]),
        ("rule folder only", &["app/c.rb"], &[], &[]),
        ("outside rule", &["spec/d.rb"], &[], &[]),
        ("outside only", &["lib/a.rb"], &["li"], &[]),
        ("shared config", &["lib/a.rb", "lib/tools/e.rb"], &[], &["/w/rb/lib"]),
        ("sorted", &["lib/db/b.rb", "lib/a.rb"], &[], &["/w/rb/lib", "/w/rb/lib/db"]),
    ];
    let paths = |items: &[&str]| items.iter().map(|item| RelPath::new(item)).collect::<Vec<_>>();
    let mut failed = Vec::new();
    for (name, inspected, only, want) in cases {
        let got = subfolder_configs(&paths(inspected), &file.rules[0], &paths(only), folder, &is_file);
        if got != want.iter().map(PathBuf::from).collect::<Vec<_>>() {
            failed.push((name, got, want));
        }
    }
    assert!(failed.is_empty(), "failed rows (name, got, want): {failed:?}");
}

#[test]
fn subfolder_configs_nested_separators() {
    let rule = rules::Rule::new("r", rules::Engine::Rubocop, "Lint/UselessAssignment");
    let dirs = subfolder_configs(&[RelPath::new("a/b/c.rb")], &rule, &[], Path::new("/repo/pkg"), &|path| {
        path == Path::new("/repo/pkg/a/b/.rubocop.yml")
    });
    let expected = if cfg!(windows) { r"/repo/pkg\a\b" } else { "/repo/pkg/a/b" };
    assert_eq!(dirs.iter().map(|p| p.to_str().unwrap()).collect::<Vec<_>>(), [expected]);
}
