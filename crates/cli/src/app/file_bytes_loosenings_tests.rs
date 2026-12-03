//! ZUT for file_bytes_loosenings.rs: rule files built in code, the files' bytes at the base and now from literal
//! tables; the base read of `err.yml` is a git error.

use super::file_bytes_loosenings::file_bytes_loosenings;
use ccvcslib::VcsError;
use rules::{Engine, Loosening, LooseningKind as K, Rule, RuleFile};
use std::path::PathBuf;

fn rule(id: &str, engine: Engine, check: &str, config: Option<&str>, embedded: Option<&'static str>) -> Rule {
    let mut rule = Rule::new(id, engine, check);
    rule.config = config.map(str::to_string);
    rule.embedded_text = embedded;
    rule
}

fn ast(id: &str, check: &str) -> Rule {
    rule(id, Engine::AstGrep, check, None, None)
}

fn file(rules: Vec<Rule>) -> RuleFile {
    let mut rf = RuleFile::new(PathBuf::from("/repo"));
    rf.rules = rules;
    rf
}

fn bytes(files: &[(&str, &str)], path: &str) -> Option<Vec<u8>> {
    files.iter().find(|(p, _)| *p == path).map(|(_, text)| text.as_bytes().to_vec())
}

fn l(kind: K, about: &str, after: &str) -> Loosening {
    Loosening { kind, about: about.to_string(), before: None, after: Some(after.to_string()) }
}

type Files = &'static [(&'static str, &'static str)];

#[test]
fn file_bytes_loosenings_finds_each_named_file_whose_bytes_changed() {
    let x_old: Files = &[("rules/x.yml", "old"), ("ruff.toml", "a")];
    let x_new: Files = &[("rules/x.yml", "new"), ("ruff.toml", "b")];
    let set_yaml = Some("id: s\n");
    let rows: Vec<(&str, Vec<Rule>, Vec<Rule>, Files, Files, Result<Vec<Loosening>, &str>)> = vec![
        ("own YAML edited", vec![ast("shape", "rules/x.yml")], vec![ast("shape", "rules/x.yml")], x_old, x_new,
         Ok(vec![l(K::CheckFileChanged, "shape", "rules/x.yml")])),
        ("own YAML unchanged", vec![ast("shape", "rules/x.yml")], vec![ast("shape", "rules/x.yml")], x_old, x_old, Ok(vec![])),
        ("own YAML gone now", vec![ast("shape", "rules/x.yml")], vec![ast("shape", "rules/x.yml")], x_old, &[],
         Ok(vec![l(K::CheckFileChanged, "shape", "rules/x.yml")])),
        ("own YAML new now", vec![ast("shape", "rules/x.yml")], vec![ast("shape", "rules/x.yml")], &[], x_new,
         Ok(vec![l(K::CheckFileChanged, "shape", "rules/x.yml")])),
        ("own YAML missing on both sides", vec![ast("shape", "rules/x.yml")], vec![ast("shape", "rules/x.yml")], &[], &[], Ok(vec![])),
        ("check moved to another file", vec![ast("shape", "rules/x.yml")], vec![ast("shape", "rules/y.yml")], x_old, x_new, Ok(vec![])),
        ("a set's YAML", vec![rule("shape", Engine::AstGrep, "rules/x.yml", None, set_yaml)],
         vec![rule("shape", Engine::AstGrep, "rules/x.yml", None, set_yaml)], x_old, x_new, Ok(vec![])),
        ("not ast-grep", vec![rule("q", Engine::Ruff, "rules/x.yml", None, None)],
         vec![rule("q", Engine::Ruff, "rules/x.yml", None, None)], x_old, x_new, Ok(vec![])),
        ("config edited", vec![rule("q", Engine::Ruff, "E1", Some("ruff.toml"), None)],
         vec![rule("q", Engine::Ruff, "E1", Some("ruff.toml"), None)], x_old, x_new,
         Ok(vec![l(K::ConfigFileChanged, "q", "ruff.toml")])),
        ("config unchanged", vec![rule("q", Engine::Ruff, "E1", Some("ruff.toml"), None)],
         vec![rule("q", Engine::Ruff, "E1", Some("ruff.toml"), None)], x_old, x_old, Ok(vec![])),
        ("config only at the base", vec![rule("q", Engine::Ruff, "E1", Some("ruff.toml"), None)],
         vec![rule("q", Engine::Ruff, "E1", None, None)], x_old, x_new, Ok(vec![])),
        ("both files edited: check then config", vec![rule("shape", Engine::AstGrep, "rules/x.yml", Some("ruff.toml"), None)],
         vec![rule("shape", Engine::AstGrep, "rules/x.yml", Some("ruff.toml"), None)], x_old, x_new,
         Ok(vec![l(K::CheckFileChanged, "shape", "rules/x.yml"), l(K::ConfigFileChanged, "shape", "ruff.toml")])),
        ("rule gone now", vec![ast("shape", "rules/x.yml")], vec![], x_old, x_new, Ok(vec![])),
        ("in the base's order", vec![ast("b", "rules/x.yml"), rule("a", Engine::Ruff, "E1", Some("ruff.toml"), None)],
         vec![rule("a", Engine::Ruff, "E1", Some("ruff.toml"), None), ast("b", "rules/x.yml")], x_old, x_new,
         Ok(vec![l(K::CheckFileChanged, "b", "rules/x.yml"), l(K::ConfigFileChanged, "a", "ruff.toml")])),
        ("git cannot read the base", vec![ast("shape", "err.yml")], vec![ast("shape", "err.yml")], x_old, x_new, Err("Unavailable")),
    ];
    for (name, base, now, at_base, at_now, expected) in rows {
        let read_base = |path: &str| -> Result<Option<Vec<u8>>, VcsError> {
            if path == "err.yml" {
                return Err(VcsError::Unavailable);
            }
            Ok(bytes(at_base, path))
        };
        let got = file_bytes_loosenings(&file(base), &file(now), &read_base, &|path| bytes(at_now, path));
        assert_eq!(got.map_err(|e| format!("{e:?}")), expected.map_err(str::to_string), "{name}");
    }
}
