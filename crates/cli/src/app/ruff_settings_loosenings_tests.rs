// codechi:test zut

use super::ruff_settings_loosenings::ruff_settings_loosenings;
use ports::RepoError;
use rules::{Engine, Loosening, LooseningKind, Rule, RuleFile};
use std::path::PathBuf;

type Files = &'static [(&'static str, &'static str)];

fn file(rules: Vec<Rule>) -> RuleFile {
    let mut rf = RuleFile::new(PathBuf::from("/repo"));
    rf.rules = rules;
    rf
}

fn ruff(id: &str) -> Rule {
    Rule::new(id, Engine::Ruff, "E1")
}

fn changed(about: &str, after: &str, read: &str) -> (Loosening, String) {
    let kind = LooseningKind::ConfigFileChanged;
    (Loosening { kind, about: about.into(), before: None, after: Some(after.into()) }, read.into())
}

fn bytes(files: Files, path: &str) -> Option<Vec<u8>> {
    assert!(!path.starts_with(".."), "read above the top: {path}");
    files.iter().find(|(p, _)| *p == path).map(|(_, text)| text.as_bytes().to_vec())
}

#[test]
fn ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule() {
    const PY_A: &str = "[project]\nname = \"a\"\n\n[tool.ruff]\nline-length = 88\n";
    const PY_B: &str = "[project]\nname = \"b\"\n\n[tool.ruff]\nline-length = 88\n";
    const PY_C: &str = "[project]\nname = \"a\"\n\n[tool.ruff]\nline-length = 100\n";
    let q = || vec![ruff("q")];
    let both = file(q());
    let error = ruff_settings_loosenings(&both, &both, ".", &|_| Err(RepoError::NotAWorkingCopy), &|_| None, &[]);
    assert_eq!(error, Err(RepoError::NotAWorkingCopy), "base read error");
    let listed_q = vec![changed("q", "./ruff.toml", "./ruff.toml")];
    type Row = (&'static str, &'static str, Vec<Rule>, Vec<Rule>, Files, Files, Vec<(Loosening, String)>,
                Vec<(Loosening, String)>);
    let rows: Vec<Row> = vec![
        ("ruff.toml changed", ".", q(), q(), &[("ruff.toml", "a")], &[("ruff.toml", "b")], vec![],
         vec![changed("q", "ruff.toml", "ruff.toml")]),
        ("ruff.toml unchanged", ".", q(), q(), &[("ruff.toml", "a")], &[("ruff.toml", "a")], vec![], vec![]),
        ("no settings on either side", ".", q(), q(), &[], &[], vec![], vec![]),
        ("pyproject changed outside tool.ruff", ".", q(), q(), &[("pyproject.toml", PY_A)],
         &[("pyproject.toml", PY_B)], vec![], vec![]),
        ("pyproject changed inside tool.ruff", ".", q(), q(), &[("pyproject.toml", PY_A)],
         &[("pyproject.toml", PY_C)], vec![], vec![changed("q", "pyproject.toml", "pyproject.toml")]),
        ("settings in a parent folder", "src/app", q(), q(), &[("ruff.toml", "a")], &[("ruff.toml", "b")], vec![],
         vec![changed("q", "../../ruff.toml", "ruff.toml")]),
        ("a pyproject that does not parse counts whole", "src", q(), q(),
         &[("src/pyproject.toml", "[tool.ruff\n"), ("ruff.toml", "a")],
         &[("src/pyproject.toml", "[tool.ruff\n# x\n"), ("ruff.toml", "a")], vec![],
         vec![changed("q", "pyproject.toml", "src/pyproject.toml")]),
        ("a nearer file now", "src", q(), q(), &[("ruff.toml", "a")],
         &[("ruff.toml", "a"), ("src/.ruff.toml", "a")], vec![], vec![changed("q", ".ruff.toml", "src/.ruff.toml")]),
        ("moved to ruff.toml.old as an import does", ".", q(), q(), &[("ruff.toml", "a")],
         &[("ruff.toml.old", "a")], vec![], vec![changed("q", "ruff.toml", "ruff.toml")]),
        ("a non-ruff rule", ".", vec![Rule::new("c", Engine::Clippy, "clippy::all")],
         vec![Rule::new("c", Engine::Clippy, "clippy::all")], &[("ruff.toml", "a")], &[("ruff.toml", "b")], vec![],
         vec![]),
        ("a rule only in now", ".", vec![], q(), &[("ruff.toml", "a")], &[("ruff.toml", "b")], vec![], vec![]),
        ("in now's order", ".", vec![ruff("a"), ruff("b")], vec![ruff("b"), ruff("a")], &[("ruff.toml", "a")],
         &[("ruff.toml", "b")], vec![],
         vec![changed("b", "ruff.toml", "ruff.toml"), changed("a", "ruff.toml", "ruff.toml")]),
        ("already listed through its config", ".", vec![ruff("q"), ruff("r")], vec![ruff("q"), ruff("r")],
         &[("ruff.toml", "a")], &[("ruff.toml", "b")], listed_q.clone(), vec![changed("r", "ruff.toml", "ruff.toml")]),
        ("another file listed through its config", ".", q(), q(), &[(".ruff.toml", "a")], &[(".ruff.toml", "b")],
         listed_q, vec![changed("q", ".ruff.toml", ".ruff.toml")]),
    ];
    for (name, folder, base, now, at_base, at_now, listed, expected) in rows {
        let read_base = |path: &str| -> Result<Option<Vec<u8>>, RepoError> { Ok(bytes(at_base, path)) };
        let got = ruff_settings_loosenings(&file(base), &file(now), folder, &read_base, &|p| bytes(at_now, p), &listed);
        assert_eq!(got.unwrap(), expected, "{name}");
    }
}
