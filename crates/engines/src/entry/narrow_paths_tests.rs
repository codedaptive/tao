// codechi:test zut
use super::narrow_paths;
use rules::{Engine, RelPath};
use std::path::Path;

fn paths(list: &[&str]) -> Vec<RelPath> {
    list.iter().map(|path| RelPath::new(path)).collect()
}

#[test]
fn narrow_paths_cases() {
    let folder = Path::new("repo");
    let files = ports_fakes::FakeFiles::new().with_folder(folder.join("lib")).with_file(folder.join("README.md"), b"");
    let cases: [(&str, Engine, &[&str], &[&str]); 8] = [
        ("eslint keeps a folder without a file extension", Engine::Eslint, &["lib", "README.md"], &["lib"]),
        ("ruff keeps a folder rather than its parent", Engine::Ruff, &["lib"], &["lib"]),
        ("ruff's files give their folder", Engine::Ruff, &["src/b.pyi", "src/a.py"], &["src"]),
        ("a file ruff does not check gives no folder", Engine::Ruff, &["src/a.py", "README.md"], &["src"]),
        ("a name that is no folder on disk and no file it checks", Engine::Ruff, &["src"], &[]),
        ("an engine that keeps every file", Engine::Gitleaks, &["Info.plist", "src"], &["Info.plist", "src"]),
        ("eslint keeps TypeScript only here", Engine::Eslint, &["README.md", "a.ts"], &["a.ts"]),
        ("rubocop keeps the Gemfile", Engine::Rubocop, &["README.md", "Gemfile"], &["Gemfile"]),
    ];
    for (label, engine, only, expected) in cases {
        assert_eq!(narrow_paths(engine, folder, &paths(only), &files), paths(expected), "{label}");
    }
}
