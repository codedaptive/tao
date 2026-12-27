// codechi:test zut
use super::rule_yaml_text;
use ports_fakes::FakeFiles;
use rules::{Engine, Rule};
use std::path::Path;

#[test]
fn rule_yaml_text_cases() {
    let files = FakeFiles::new().with_file("w/names.yml", "id: repository\n");
    let repository = Rule::new("names", Engine::AstGrep, "names.yml");
    let embedded = Rule { embedded_text: Some("id: embedded\n"), ..repository.clone() };
    let missing = Rule::new("missing", Engine::AstGrep, "missing.yml");
    for (name, rule, expected) in [
        ("embedded wins", &embedded, Ok("id: embedded\n")),
        ("repository file", &repository, Ok("id: repository\n")),
        ("missing file", &missing, Err("cannot read ast-grep rule missing.yml: no such file or folder")),
    ] {
        let got = rule_yaml_text(rule, Path::new("/w"), &files, &[]);
        assert_eq!(got.as_deref().map_err(String::as_str), expected, "{name}");
    }
}
