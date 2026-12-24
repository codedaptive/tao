// codechi:test zut

use super::file_bytes_loosenings::file_bytes_loosenings;
use ports::RepoError;
use crate::UsageError;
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

fn l(kind: K, about: &str, after: &str) -> (Loosening, String) {
    lr(kind, about, after, after)
}

fn lr(kind: K, about: &str, after: &str, read: &str) -> (Loosening, String) {
    (Loosening { kind, about: about.to_string(), before: None, after: Some(after.to_string()) }, read.to_string())
}

fn inside(path: &str) -> Result<Option<String>, RepoError> {
    if path == "/broken" { return Err(RepoError::Failed { message: "no top".into(), exit_status: None }); }
    Ok(match path {
        "/repo/rules/x.yml" => Some("rules/x.yml".into()),
        "/repo/ruff.toml" => Some("ruff.toml".into()),
        _ => None,
    })
}

type Files = &'static [(&'static str, &'static str)];

type Row = (&'static str, Vec<Rule>, Vec<Rule>, Files, Files, Result<Vec<(Loosening, String)>, UsageError>);

#[cfg(windows)]
fn outside_on_windows(path: &'static str, what: &str) -> Row {
    (path, vec![ast("shape", path)], vec![ast("shape", path)], &[], &[], Err(UsageError {
        what: what.into(),
        fix: concat!("Keep each file a rule's check or config names inside the repository, ",
                     "or leave --loosened out.").into(),
    }))
}

#[test]
fn file_bytes_loosenings_finds_each_named_file_whose_bytes_changed() {
    let x_old: Files = &[("rules/x.yml", "old"), ("ruff.toml", "a")];
    let x_new: Files = &[("rules/x.yml", "new"), ("ruff.toml", "b")];
    let set_yaml = Some("id: s\n");
    let rows: Vec<Row> = vec![
        ("own YAML edited", vec![ast("shape", "rules/x.yml")], vec![ast("shape", "rules/x.yml")], x_old, x_new,
         Ok(vec![l(K::CheckFileChanged, "shape", "rules/x.yml")])),
        ("own YAML unchanged", vec![ast("shape", "rules/x.yml")], vec![ast("shape", "rules/x.yml")],
         x_old, x_old, Ok(vec![])),
        ("own YAML gone now", vec![ast("shape", "rules/x.yml")], vec![ast("shape", "rules/x.yml")], x_old, &[],
         Ok(vec![l(K::CheckFileChanged, "shape", "rules/x.yml")])),
        ("own YAML new now", vec![ast("shape", "rules/x.yml")], vec![ast("shape", "rules/x.yml")], &[], x_new,
         Ok(vec![l(K::CheckFileChanged, "shape", "rules/x.yml")])),
        ("own YAML missing on both sides", vec![ast("shape", "rules/x.yml")], vec![ast("shape", "rules/x.yml")],
         &[], &[], Ok(vec![])),
        ("check moved to another file", vec![ast("shape", "rules/x.yml")], vec![ast("shape", "rules/y.yml")],
         x_old, x_new, Ok(vec![])),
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
        ("both files edited: check then config",
         vec![rule("shape", Engine::AstGrep, "rules/x.yml", Some("ruff.toml"), None)],
         vec![rule("shape", Engine::AstGrep, "rules/x.yml", Some("ruff.toml"), None)], x_old, x_new,
         Ok(vec![l(K::CheckFileChanged, "shape", "rules/x.yml"), l(K::ConfigFileChanged, "shape", "ruff.toml")])),
        ("rule gone now", vec![ast("shape", "rules/x.yml")], vec![], x_old, x_new, Ok(vec![])),
        ("in the base's order", vec![ast("b", "rules/x.yml"), rule("a", Engine::Ruff, "E1", Some("ruff.toml"), None)],
         vec![rule("a", Engine::Ruff, "E1", Some("ruff.toml"), None), ast("b", "rules/x.yml")], x_old, x_new,
         Ok(vec![l(K::CheckFileChanged, "b", "rules/x.yml"), l(K::ConfigFileChanged, "a", "ruff.toml")])),
        ("git cannot read the base", vec![ast("shape", "../x.yml")], vec![ast("shape", "../x.yml")],
         x_old, x_new, Err(UsageError {
             what: concat!("rule shape: git could not read ../x.yml at the base: ",
                           "fatal: '../x.yml' is outside repository").into(),
             fix: concat!("Keep each file a rule's check or config names inside the repository, ",
                          "or leave --loosened out.").into(),
         })),
        ("top error", vec![ast("shape", "/broken")], vec![ast("shape", "/broken")], &[], &[], Err(UsageError {
            what: "rule shape: git could not read /broken at the base: no top".into(),
            fix: "Keep each file a rule's check or config names inside the repository, or leave --loosened out.".into(),
        })),
        ("now embedded", vec![ast("shape", "rules/x.yml")],
         vec![rule("shape", Engine::AstGrep, "rules/x.yml", None, set_yaml)], x_old, x_new, Ok(vec![])),
        ("config moved", vec![rule("q", Engine::Ruff, "E1", Some("ruff.toml"), None)],
         vec![rule("q", Engine::Ruff, "E1", Some("other.toml"), None)], x_old, x_new, Ok(vec![])),
        ("absolute config inside", vec![rule("q", Engine::Ruff, "E1", Some("/repo/ruff.toml"), None)],
         vec![rule("q", Engine::Ruff, "E1", Some("/repo/ruff.toml"), None)], x_old, x_new,
         Ok(vec![lr(K::ConfigFileChanged, "q", "/repo/ruff.toml", "ruff.toml")])),
        ("absolute config inside unchanged", vec![rule("q", Engine::Ruff, "E1", Some("/repo/ruff.toml"), None)],
         vec![rule("q", Engine::Ruff, "E1", Some("/repo/ruff.toml"), None)], x_old, x_old, Ok(vec![])),
        ("absolute check inside", vec![ast("shape", "/repo/rules/x.yml")], vec![ast("shape", "/repo/rules/x.yml")],
         x_old, x_new, Ok(vec![lr(K::CheckFileChanged, "shape", "/repo/rules/x.yml", "rules/x.yml")])),
        ("absolute check outside", vec![ast("shape", "/elsewhere/x.yml")], vec![ast("shape", "/elsewhere/x.yml")],
         &[], &[], Err(UsageError {
             what: "rule shape: /elsewhere/x.yml has no copy in git at the base: it is outside the repository".into(),
             fix: concat!("Keep each file a rule's check or config names inside the repository, ",
                          "or leave --loosened out.").into(),
         })),
    ];
    #[cfg(windows)]
    let rows: Vec<Row> = rows.into_iter().chain([
        outside_on_windows("C:/x", "rule shape: C:/x has no copy in git at the base: it is outside the repository"),
        outside_on_windows("C:\\x", "rule shape: C:\\x has no copy in git at the base: it is outside the repository"),
        outside_on_windows("\\x", "rule shape: \\x has no copy in git at the base: it is outside the repository"),
        outside_on_windows("C:x", "rule shape: C:x has no copy in git at the base: it is outside the repository"),
    ]).collect();
    for (name, base, now, at_base, at_now, expected) in rows {
        let read_base = |path: &str| -> Result<Option<Vec<u8>>, RepoError> {
            assert!(!path.starts_with('/'), "{name}: at_base called for {path}");
            if path == "../x.yml" {
                return Err(RepoError::Failed {
                    message: "fatal: '../x.yml' is outside repository".into(),
                    exit_status: Some(128),
                });
            }
            Ok(bytes(at_base, path))
        };
        let got = file_bytes_loosenings(&file(base), &file(now), &read_base, &|path| bytes(at_now, path), &inside);
        assert_eq!(got, expected, "{name}");
    }
}
