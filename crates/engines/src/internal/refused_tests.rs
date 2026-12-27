// codechi:test zut
use crate::refused::refused;
use crate::types::Stop;
use rules::{Engine, Rule, RuleFile, RuleSetting};
use std::path::Path;

const ABS: &str = if cfg!(windows) { "C:/abs/names.yml" } else { "/abs/names.yml" };

/// The one rule of a rule file: `engine`, `check`, then `extra` (TOML lines).
fn rule(engine: &str, check: &str, extra: &str) -> Rule {
    let text = format!("version = 1\n[[rule]]\nid = \"r\"\nengine = \"{engine}\"\ncheck = \"{check}\"\nfix = \"f\"\n{extra}");
    RuleFile::parse(&text, Path::new(".")).unwrap().rules.remove(0)
}

#[test]
fn a_refused_check_or_param_is_failed_with_its_flows_stderr_and_any_other_rule_is_not_refused() {
    let abs_refused = format!("ast-grep rule {ABS} is an absolute path: a check names a file inside the rule file's folder (override: ast_grep_rule_outside_folder)");
    let name = Engine::Tessera.name();
    let tessera_refused = format!("{name} param a: a {name} rule takes no params");
    let cases: [(&str, &str, &str, Option<&str>); 38] = [
        ("ripgrep", "needle", "params = { ignore_case = \"yes\" }", Some("ripgrep param ignore_case: must be a boolean")),
        ("ripgrep", "needle", "params = { nope = true }", Some("ripgrep param nope: a ripgrep rule reads only the `ignore_case` param")),
        ("pmd", "category/java/bestpractices.xml", "config = \"\"", Some("pmd takes no config file; remove config from rule r")),
        ("ruff", "E711", "config = \"ruff.toml\"", None),
        ("yamllint", "truthy", "config = \".yamllint\"", None),
        (
            "ruff",
            "flake8-bugbear",
            "",
            Some("ruff check `flake8-bugbear`: `flake8-bugbear` is not a rule code, a code prefix or ALL, so cctao cannot tell which findings it selects"),
        ),
        (
            "shellcheck",
            "sc2086",
            "",
            Some("shellcheck check `sc2086` is not one ShellCheck code such as `SC2086`, so cctao cannot tell which findings it selects"),
        ),
        (
            "swiftlint",
            "custom_rules",
            "",
            Some("swiftlint check `custom_rules` names no rule swiftlint runs under --only-rule: name the custom rule's own identifier"),
        ),
        (
            "ruff", "E711", "params = { nope = [\"x\"] }\n",
            Some("ruff param nope: a ruff rule reads only the `max_complexity`, `ignore`, `per_file_ignores` param"),
        ),
        ("shellcheck", "SC2086", "params = { x = [\"y\"] }\n", Some("shellcheck param x: a shellcheck rule takes no params")),
        ("ruff", "E711", "params = { max_complexity = 5 }\n", Some("ruff param max_complexity: read only with check `C901`")),
        (
            "clippy",
            "clippy::excessive_nesting",
            "params = { max_nesting = 0 }\n",
            Some("clippy param max_nesting: must be a whole number from 1 to 1000"),
        ),
        (
            "git",
            "test_ratio",
            "params = { max_ratio = 0, floor = 40, test_paths = [\"t/**\"] }\n",
            Some("git param max_ratio: must be a number from 0.1 to 100"),
        ),
        (
            "git",
            "test_ratio",
            "params = { foo = 1 }\n",
            Some("git param foo: a git test_ratio rule reads only the `max_ratio`, `floor`, `test_paths` param"),
        ),
        ("git", "co_change", "params = { changed = [\"src/*.rs\"] }\n", Some("git param with: a git rule needs it")),
        ("ast-grep", ABS, "", Some(abs_refused.as_str())),
        ("ast-grep", "../x.yml", "", Some("ast-grep rule ../x.yml is outside the rule file's folder (override: ast_grep_rule_outside_folder)")),
        ("ast-grep", "a/../../x.yml", "", Some("ast-grep rule a/../../x.yml is outside the rule file's folder (override: ast_grep_rule_outside_folder)")),
        ("ast-grep", "../rules/x.yml", "", Some("ast-grep rule ../rules/x.yml is outside the rule file's folder (override: ast_grep_rule_outside_folder)")),
        ("ast-grep", "./../x.yml", "", Some("ast-grep rule ./../x.yml is outside the rule file's folder (override: ast_grep_rule_outside_folder)")),
        ("ast-grep", "x.yml", "", None),
        ("ast-grep", "a/../x.yml", "", None),
        ("ast-grep", "./x.yml", "", None),
        ("ast-grep", "a/b/../../x.yml", "", None),
        ("ting", "slop", "params = { a = \"b\" }\n", Some(tessera_refused.as_str())),
        ("clippy", "rustdoc::broken_intra_doc_links", "", Some("clippy check `rustdoc::broken_intra_doc_links` is a rustdoc lint: clippy never runs rustdoc lints, so cctao cannot report it")),
        ("ruff", "E711", "", None),
        ("ruff", "C901", "params = { max_complexity = 5 }\n", None),
        ("ast-grep", "names.yml", "params = { nope = [\"x\"] }\n", None),
        ("ast-grep", "names.yml", "params = { count = \"wrong\" }\n", Some("param count in names.yml: takes only \"setup-vs-tests\"")),
        ("ast-grep", "names.yml", "params = { count = 3 }\n", Some("param count in names.yml: takes only \"setup-vs-tests\"")),
        (
            "ast-grep",
            "names.yml",
            "params = { shared_setup = [\"common/**\"] }\n",
            Some("param shared_setup in names.yml: needs count = \"setup-vs-tests\""),
        ),
        (
            "ast-grep",
            "names.yml",
            "params = { count = \"setup-vs-tests\", shared_setup = \"common/**\" }\n",
            Some("param shared_setup in names.yml: not a list of globs"),
        ),
        ("ast-grep", "names.yml", "params = { count = \"setup-vs-tests\", shared_setup = [\"common/**\"] }\n", None),
        ("ast-grep", "names.yml", r#"params = { resolve = "cfg", count = 3 }"#,
            Some("param count in names.yml: resolve takes no other param")),
        ("ast-grep", "names.yml", r#"params = { resolve = "cfg", limit = 5 }"#,
            Some("param limit in names.yml: resolve takes no other param")),
        ("ast-grep", "names.yml", "params = { resolve = 3 }",
            Some("param resolve in names.yml: not a string naming Ting's config")),
        ("ast-grep", "names.yml", r#"params = { resolve = "ccting.json" }"#, None),
    ];
    let mut wrong = Vec::new();
    let outside = RuleSetting::AstGrepRuleOutsideFolder;
    let through = RuleSetting::AstGrepRuleThroughLinks;
    let hard = RuleSetting::AstGrepRuleHardLinked;
    let climb = "ast-grep rule ../x.yml is outside the rule file's folder (override: ast_grep_rule_outside_folder)";
    let overrides = [
        (ABS, outside, None),
        ("../x.yml", outside, None),
        (ABS, through, Some(abs_refused.as_str())),
        ("../x.yml", through, Some(climb)),
        (ABS, hard, Some(abs_refused.as_str())),
        ("../x.yml", hard, Some(climb)),
    ];
    let defaults = cases.into_iter().map(|(engine, check, extra, stderr)| (engine, check, extra, None, stderr));
    let settings = overrides.into_iter().map(|(check, setting, stderr)| ("ast-grep", check, "", Some(setting), stderr));
    for (engine, check, extra, setting, stderr) in defaults.chain(settings) {
        let want = stderr.map(|stderr| Stop::Failed { code: None, stderr: stderr.to_string() });
        let got = refused(&rule(engine, check, extra), setting.as_slice());
        if got != want {
            wrong.push(format!("{engine} {check} {extra} {setting:?}: got {got:?}, expected {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn an_ast_grep_rule_carrying_its_yaml_is_not_refused_for_a_check_outside_the_folder() {
    for check in ["/abs/names.yml", "../x.yml"] {
        let mut carried = rule("ast-grep", check, "");
        carried.embedded_text = Some("id: names\nlanguage: rust\nrule:\n  pattern: $X.unwrap()\n");
        assert_eq!(refused(&carried, &[]), None, "{check}");
    }
}

#[test]
fn config_is_refused_for_exactly_the_engines_that_take_none() {
    let cases = [
        (Engine::Pmd, "pmd takes no config file; remove config from rule r"),
        (Engine::Dart, "dart takes no config file; remove config from rule r"),
        (Engine::Vulture, "vulture takes no config file; remove config from rule r"),
        (Engine::Periphery, "periphery takes no config file; remove config from rule r"),
        (Engine::CargoAudit, "cargo-audit takes no config file; remove config from rule r"),
        (Engine::Clippy, "clippy takes no config file; remove config from rule r"),
        (Engine::AstGrep, "ast-grep takes no config file; remove config from rule r"),
        (Engine::Git, "git takes no config file; remove config from rule r"),
        (Engine::Markdownlint, "markdownlint takes no config file; remove config from rule r"),
        (Engine::CargoMetadata, "cargo-metadata takes no config file; remove config from rule r"),
        (Engine::SwiftPackage, "swift-package takes no config file; remove config from rule r"),
        (Engine::Ripgrep, "ripgrep takes no config file; remove config from rule r"),
        (Engine::Tessera, "ting takes no config file; remove config from rule r"),
    ];
    let mut wrong = Vec::new();
    for (engine, _) in cases {
        if !Engine::ALL.contains(&engine) {
            wrong.push(format!("{engine:?} is missing from Engine::ALL"));
        }
    }
    for engine in Engine::ALL {
        let mut configured = rule("ruff", "E711", "config = \"x\"");
        configured.engine = engine;
        let got = refused(&configured, &[]);
        if let Some((_, stderr)) = cases.iter().find(|(listed, _)| *listed == engine) {
            let want = Some(Stop::Failed { code: None, stderr: (*stderr).to_string() });
            if got != want {
                wrong.push(format!("{engine:?}: got {got:?}, expected {want:?}"));
            }
        } else if matches!(&got, Some(Stop::Failed { stderr, .. }) if stderr.ends_with("takes no config file; remove config from rule r")) {
            wrong.push(format!("{engine:?}: unexpected config refusal {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
