// codechi:test zut

use crate::{Engine, Rule, RuleFile, Scope};
use std::path::Path;

#[test]
fn excludes_every_path_cases() {
    for (exclude, expected) in [
        (vec!["**"], true),
        (vec!["**/**"], true),
        (vec!["**/*"], true),
        (vec!["src/**", "**", "*.rs"], true),
        (vec!["src/**", "**/**", "*.rs"], true),
        (vec!["src/**", "**/*", "*.rs"], true),
        (vec!["*"], false),
        (vec!["**/*.rs"], false),
        (vec!["src/**"], false),
        (vec![""], false),
        (vec![], false),
    ] {
        let globs: Vec<String> = exclude.iter().map(|glob| (*glob).to_string()).collect();
        let scope = Scope::build(&[], &globs, None).unwrap();
        assert_eq!(scope.excludes_every_path(), expected, "exclude = {exclude:?}");
    }
}

#[test]
fn an_outside_kit_path_counts_as_an_exclude() {
    for (path, expected) in [("**", true), ("src/**", false)] {
        let text = format!(
            "version = 1\n[kits.outside]\npaths = ['{path}']\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E711'\nfix = 'f'\noutside_kits = ['outside']\n"
        );
        let file = RuleFile::parse(&text, Path::new(".")).unwrap();
        assert_eq!(file.rules[0].scope.excludes_every_path(), expected, "outside kit path = {path}");
    }
}

#[test]
fn rule_new_scope_excludes_nothing() {
    assert!(!Rule::new("r", Engine::Ruff, "E711").scope.excludes_every_path());
}
