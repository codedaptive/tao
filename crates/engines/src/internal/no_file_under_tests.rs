// codechi:test rit
use crate::no_file_under::no_file_under;
use rules::{Engine, RelPath, Rule, RuleFile};
use std::path::Path;

fn rule(engine: &str, check: &str, scope: &str) -> Rule {
    let text = format!("version = 1\n[[rule]]\nid = \"r\"\nengine = \"{engine}\"\ncheck = \"{check}\"\n{scope}\nfix = \"f\"\n");
    RuleFile::parse(&text, Path::new(".")).unwrap().rules.remove(0)
}

fn paths(list: &[&str]) -> Vec<RelPath> {
    list.iter().map(|path| RelPath::new(path)).collect()
}

#[test]
fn no_file_under_cases() {
    let ruff = rule("ruff", "E711", "paths = [\"src/**\"]");
    let yaml = rule("yamllint", "truthy", "");
    let shell = Rule::new("shell", Engine::ShellCheck, "SC2086");
    let swift = Rule::new("swift", Engine::SwiftLint, "force_cast");
    let rust = Rule {
        embedded_text: Some("id: no-unwrap\nlanguage: rust\nrule:\n  pattern: $X.unwrap()\n"),
        ..Rule::new("tm-no-unwrap", Engine::AstGrep, "no-unwrap.yml")
    };
    let mut template = Rule {
        embedded_text: Some("id: no-unwrap\nlanguage: \"{{lang}}\"\nrule:\n  pattern: $X.unwrap()\n"),
        ..rust.clone()
    };
    let unfilled = template.clone();
    let mut bad_count = rust.clone();
    bad_count.params.insert("count".into(), "invalid".into());
    template.params.insert("lang".into(), "rust".into());
    let own = Rule::new("own", Engine::AstGrep, "rules/own.yml");
    let files = paths(&["src/a.py", "src/notes.txt", "srcx/b.py", "lib/c.py", "ci.yml"]);
    let bin = paths(&["README.md", "bin/deploy"]);
    let scripts = paths(&["bin/deploy"]);
    let listed = Some(scripts.as_slice());
    let code = paths(&["README.md", "app/a.swift", "src/a.rs"]);
    type Case<'a> = (&'a str, &'a Rule, &'a [RelPath], Option<&'a [RelPath]>, &'a [&'a str], bool);
    let cases: &[Case<'_>] = &[
        ("no only: the whole folder", &ruff, &files, None, &[], false),
        ("a file of the rule under a folder entry", &ruff, &files, None, &["src"], false),
        ("a file entry naming the rule's file", &ruff, &files, None, &["src/a.py"], false),
        ("only a file out of the rule's paths", &ruff, &files, None, &["lib"], true),
        ("a look-alike folder is not under", &ruff, &files, None, &["src/a"], true),
        ("only a file its engine does not check", &ruff, &files, None, &["src/notes.txt"], true),
        ("an entry naming no listed file", &ruff, &files, None, &["gone"], true),
        ("yamllint's YAML under the paths", &yaml, &files, None, &["ci.yml", "lib"], false),
        ("Markdown is not a listed script", &shell, &bin, listed, &["README.md"], true),
        ("bin contains a listed script", &shell, &bin, listed, &["bin"], false),
        ("scripts unknown", &shell, &bin, None, &["README.md"], false),
        ("SwiftLint skips Markdown", &swift, &code, None, &["README.md"], true),
        ("SwiftLint keeps Swift", &swift, &code, None, &["app/a.swift"], false),
        ("Rust rule skips Markdown", &rust, &code, None, &["README.md"], true),
        ("src contains Rust", &rust, &code, None, &["src"], false),
        ("filled language keeps Rust", &template, &code, None, &["src"], false),
        ("filled language skips Markdown", &template, &code, None, &["README.md"], true),
        ("missing template value", &unfilled, &code, None, &["README.md"], false),
        ("invalid count", &bad_count, &code, None, &["README.md"], false),
        ("no folder for repository YAML", &own, &code, None, &["README.md"], false),
    ];
    for &(label, rule, files, scripts, only, expected) in cases {
        assert_eq!(no_file_under(rule, files, scripts, &paths(only), None), expected, "{label}");
    }
}
