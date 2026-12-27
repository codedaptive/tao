// codechi:test zut
use super::ast_grep_listed;
use crate::types::Stop;
use ports::Oid;
use ports_fakes::{FakeFiles, FakeRepo};
use rules::{Engine, RelPath, Rule, NO_FILE_UNDER_PATHS_WHY};
use std::path::Path;

#[test]
fn ast_grep_listed_cases() {
    let folder = Path::new(crate::fake_top::FAKE_TOP);
    let embedded = Rule { embedded_text: Some("language: JavaScript\n"), ..Rule::new("js", Engine::AstGrep, "js.yml") };
    let mut template = Rule::new("names", Engine::AstGrep, "names.yml");
    template.params.insert("lang".into(), "JavaScript".into());
    let missing = Rule::new("missing", Engine::AstGrep, "missing.yml");
    let unfilled = Rule { embedded_text: Some("language: JavaScript\nmessage: '{{resolve}}'\n"), ..embedded.clone() };
    let mut resolve = unfilled.clone();
    resolve.params.insert("resolve".into(), "ccting.json".into());
    let no_files = || Some(Stop::NoFiles { why: "no file its engine checks".into() });
    let none_under = Some(Stop::NoFiles { why: NO_FILE_UNDER_PATHS_WHY.into() });
    let clean = "ruleDirs: []";
    let whole: &[RelPath] = &[];
    let src: &[RelPath] = &[RelPath::new("src")];
    for (name, rule, path, only, sgconfig, expected) in [
        ("other language", &embedded, "src/b.py", whole, clean, no_files()),
        ("other language, narrowed", &embedded, "src/b.py", src, clean, none_under),
        ("same language", &embedded, "src/a.js", whole, clean, None),
        ("filled repository YAML", &template, "src/b.py", whole, clean, no_files()),
        ("unreadable YAML", &missing, ".hidden.js", whole, clean, None),
        ("missing parameter", &unfilled, "src/b.py", whole, clean, None),
        ("resolve mode", &resolve, "src/b.py", whole, clean, None),
        ("refused sgconfig", &embedded, "src/b.py", whole, "customLanguages: {}", None),
    ] {
        let files = FakeFiles::new()
            .with_file(folder.join(path), "")
            .with_file(folder.join("names.yml"), "language: {{lang}}\n")
            .with_file(folder.join("sgconfig.yml"), sgconfig);
        let repo = FakeRepo::new()
            .with_copy(folder.into(), Oid("abc".into()), vec![], vec![path.into()], vec![], vec![]);
        let ports = crate::EnginePorts { repo: &repo, files: &files, ..crate::fake_ports::fake_ports() };
        assert_eq!(ast_grep_listed(rule, Some(folder), only, ports, &[]), expected, "{name}");
    }
}
