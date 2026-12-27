// codechi:test zut
use crate::no_file_listed::no_file_listed;
use crate::types::Stop;
use ports::Oid;
use ports_fakes::{FakeFiles, FakeRepo};
use rules::{Engine, RelPath, Rule, RuleFile, NO_FILE_UNDER_PATHS_WHY};
use std::cell::Cell;
use std::path::Path;

#[test]
fn no_file_listed_cases() {
    let text = "version = 1\n[[rule]]\nid = \"r\"\nengine = \"ruff\"\ncheck = \"SC2086\"\nfix = \"f\"\npaths = [\"docs/**\"]\n";
    let rule = RuleFile::parse(text, Path::new(".")).unwrap().rules.remove(0);
    let called = Cell::new(false);
    let scripts = |_: &Path| {
        called.set(true);
        Err(Stop::Failed { code: None, stderr: "listing failed".into() })
    };
    assert_eq!(no_file_listed(&rule, Some(Path::new("/repo")), &[], &scripts, crate::fake_ports::fake_ports(), &[]), None);
    assert!(!called.get(), "Ruff must not list scripts");
}

#[test]
fn no_file_listed_ast_grep_cases() {
    let folder = Path::new(crate::fake_top::FAKE_TOP);
    let embedded = Rule { embedded_text: Some("language: JavaScript\n"), ..Rule::new("js", Engine::AstGrep, "js.yml") };
    let whole: &[RelPath] = &[];
    let src: &[RelPath] = &[RelPath::new("src")];
    for (path, only, expected) in [
        ("src/b.py", whole, Some("no file its engine checks")),
        ("src/b.py", src, Some(NO_FILE_UNDER_PATHS_WHY)),
        ("src/a.js", whole, None),
    ] {
        let files = FakeFiles::new().with_file(folder.join(path), "");
        let repo = FakeRepo::new()
            .with_copy(folder.into(), Oid("abc".into()), vec![], vec![path.into()], vec![], vec![]);
        let ports = crate::EnginePorts { repo: &repo, files: &files, ..crate::fake_ports::fake_ports() };
        let got = no_file_listed(&embedded, Some(folder), only, &|_| panic!("unexpected script listing"), ports, &[]);
        assert_eq!(got.as_deref(), expected, "{path} {only:?}");
    }
}

#[test]
fn no_file_listed_swiftlint_cases() {
    let folder = Path::new(crate::fake_top::FAKE_TOP);
    let rule = Rule::new("casts", Engine::SwiftLint, "force_cast");
    for (path, expected) in [("src/b.py", Some("no file its engine checks")), ("src/a.swift", None)] {
        let files = FakeFiles::new().with_file(folder.join(path), "");
        let repo = crate::fake_copy::fake_copy(&[path]);
        let ports = crate::EnginePorts { repo: &repo, files: &files, ..crate::fake_ports::fake_ports() };
        let got = no_file_listed(&rule, Some(folder), &[], &|_| panic!("unexpected script listing"), ports, &[]);
        assert_eq!(got.as_deref(), expected, "{path}");
    }
}
