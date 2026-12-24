// codechi:test zut

use crate::no_file_rules_listed::no_file_rules_listed;
use crate::types::Stop;
use crate::NoFileRule;
use rules::{Engine, RelPath, RuleFile};
use std::cell::Cell;
use std::path::{Path, PathBuf};

#[test]
fn outside_kit_excluding_every_path_needs_no_listing() {
    let text = "version = 1\n[kits.all]\npaths = [\"**\"]\n[[rule]]\nid = \"r\"\nengine = \"clippy\"\ncheck = \"clippy::bool_comparison\"\nfix = \"f\"\noutside_kits = [\"all\"]\n";
    let file = RuleFile::parse(text, Path::new(".")).unwrap();
    let called = Cell::new(false);
    let scripts = |_: &Path| {
        called.set(true);
        Ok(Vec::new())
    };
    let got = no_file_rules_listed(&file, Some(Path::new("/repo")), Ok(None), &scripts, crate::fake_ports::fake_ports());
    assert_eq!(got, vec![NoFileRule {
        rule: "r".into(), engine: Engine::Clippy,
        why: "its paths match no file in the rule file's folder".into(),
    }]);
    assert!(!called.get());
}

#[test]
fn no_file_rules_listed_cases() {
    const NO_MATCH: &str = "its paths match no file in the rule file's folder";
    const NO_SCRIPT: &str = "no file its engine checks";
    type RuleSpec = (&'static str, &'static str, &'static str, &'static str);
    type Expected = (&'static str, Engine, &'static str);
    struct Case {
        name: &'static str,
        rules: Vec<RuleSpec>,
        files: Result<Option<Vec<&'static str>>, ()>,
        folder: bool,
        scripts: Option<Result<Vec<&'static str>, ()>>,
        expected: Vec<Expected>,
    }
    let ruff = ("ruff-rule", "ruff", "E711", "paths = [\"src/**\"]");
    let shell = ("shell-rule", "shellcheck", "SC2086", "paths = [\"docs/**\"]");
    let refused_ruff = ("refused-ruff", "ruff", "E711", "paths = [\"src/**\"]\nparams = { nope = [\"x\"] }");
    let refused_shell = ("refused-shell", "shellcheck", "SC2086", "paths = [\"docs/**\"]\nparams = { x = [\"y\"] }");
    let base_ruff = ("base-ruff", "ruff", "E711", "paths = [\"src/**\"]\nonly_with_base = true");
    let base_shell = ("base-shell", "shellcheck", "SC2086", "paths = [\"docs/**\"]\nonly_with_base = true");
    let cases = vec![
        Case { name: "failed excluded", rules: vec![("r", "ruff", "E711", "exclude = [\"**\"]")], files: Err(()), folder: true, scripts: None, expected: vec![("r", Engine::Ruff, NO_MATCH)] },
        Case { name: "failed ruff", rules: vec![ruff], files: Err(()), folder: true, scripts: None, expected: vec![] },
        Case { name: "failed refused", rules: vec![refused_ruff], files: Err(()), folder: true, scripts: None, expected: vec![] },
        Case { name: "failed shell", rules: vec![shell], files: Err(()), folder: true, scripts: Some(Ok(vec![])), expected: vec![] },
        Case { name: "kind 1", rules: vec![ruff], files: Ok(Some(vec!["docs/readme.md"])), folder: true, scripts: None, expected: vec![("ruff-rule", Engine::Ruff, NO_MATCH)] },
        Case { name: "kind 2", rules: vec![shell], files: Ok(Some(vec!["docs/readme.md"])), folder: true, scripts: Some(Ok(vec!["elsewhere/a.sh"])), expected: vec![("shell-rule", Engine::ShellCheck, NO_SCRIPT)] },
        Case { name: "refused kind 1", rules: vec![refused_ruff], files: Ok(Some(vec!["docs/readme.md"])), folder: true, scripts: None, expected: vec![] },
        Case { name: "config refused before no file", rules: vec![("pmd-rule", "pmd", "category/java/bestpractices.xml", "paths = [\"src/**\"]\nconfig = \"x\"")], files: Ok(Some(vec!["docs/readme.md"])), folder: true, scripts: None, expected: vec![] },
        Case { name: "refused kind 2", rules: vec![refused_shell], files: Ok(Some(vec!["docs/readme.md"])), folder: true, scripts: None, expected: vec![] },
        Case { name: "base kind 1", rules: vec![base_ruff], files: Ok(Some(vec!["docs/readme.md"])), folder: true, scripts: None, expected: vec![("base-ruff", Engine::Ruff, NO_MATCH)] },
        Case { name: "base kind 2", rules: vec![base_shell], files: Ok(Some(vec!["docs/readme.md"])), folder: true, scripts: Some(Ok(vec![])), expected: vec![("base-shell", Engine::ShellCheck, NO_SCRIPT)] },
        Case { name: "no files listing", rules: vec![ruff], files: Ok(None), folder: true, scripts: None, expected: vec![] },
        Case { name: "exclude all without listing", rules: vec![("r", "clippy", "clippy::bool_comparison", "exclude = [\"**\"]")], files: Ok(None), folder: true, scripts: None, expected: vec![("r", Engine::Clippy, NO_MATCH)] },
        Case { name: "scripts listing failed", rules: vec![shell], files: Ok(Some(vec!["docs/readme.md"])), folder: true, scripts: Some(Err(())), expected: vec![] },
        Case { name: "no folder", rules: vec![shell], files: Ok(Some(vec!["docs/readme.md"])), folder: false, scripts: None, expected: vec![] },
        Case { name: "matching file", rules: vec![ruff], files: Ok(Some(vec!["src/a.py"])), folder: true, scripts: None, expected: vec![] },
        Case { name: "matching script", rules: vec![shell], files: Ok(Some(vec!["docs/a.sh"])), folder: true, scripts: Some(Ok(vec!["docs/a.sh"])), expected: vec![] },
        Case { name: "kind 1 before kind 2", rules: vec![shell], files: Ok(Some(vec!["elsewhere/a.txt"])), folder: true, scripts: Some(Ok(vec![])), expected: vec![("shell-rule", Engine::ShellCheck, NO_MATCH)] },
        Case { name: "rule-file order", rules: vec![shell, refused_ruff, base_ruff, ruff], files: Ok(Some(vec!["docs/readme.md"])), folder: true, scripts: Some(Ok(vec![])), expected: vec![("shell-rule", Engine::ShellCheck, NO_SCRIPT), ("base-ruff", Engine::Ruff, NO_MATCH), ("ruff-rule", Engine::Ruff, NO_MATCH)] },
    ];
    let mut wrong = Vec::new();
    for case in cases {
        let mut text = String::from("version = 1\n");
        for (id, engine, check, extra) in case.rules {
            text.push_str(&format!("[[rule]]\nid = \"{id}\"\nengine = \"{engine}\"\ncheck = \"{check}\"\nfix = \"f\"\n{extra}\n"));
        }
        let file = RuleFile::parse(&text, Path::new(".")).unwrap();
        let files = case.files
            .map(|listing| listing.map(|paths| paths.into_iter().map(RelPath::new).collect::<Vec<_>>()))
            .map_err(|()| Stop::Failed { code: Some(128), stderr: "fatal: index file corrupt".into() });
        let unexpected_call = Cell::new(false);
        let scripts = |folder: &Path| {
            if folder != Path::new("/repo") || files.is_err() || case.scripts.is_none() {
                unexpected_call.set(true);
            }
            match case.scripts.as_ref() {
                Some(Ok(paths)) => Ok(paths.iter().map(|path| PathBuf::from(*path)).collect()),
                _ => Err(Stop::Failed { code: None, stderr: "listing failed".into() }),
            }
        };
        let expected: Vec<_> = case.expected.into_iter().map(|(rule, engine, why)| NoFileRule {
            rule: rule.into(), engine, why: why.into(),
        }).collect();
        let got = no_file_rules_listed(&file, case.folder.then_some(Path::new("/repo")), files.as_ref().map(|paths| paths.as_deref()), &scripts, crate::fake_ports::fake_ports());
        if got != expected || unexpected_call.get() {
            wrong.push(format!("{}: got {got:?}, expected {expected:?}, unexpected lister call: {}", case.name, unexpected_call.get()));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn no_file_rules_listed_swiftlint_without_a_swift_file() {
    let text = "version = 1\n[[rule]]\nid = \"casts\"\nengine = \"swiftlint\"\ncheck = \"force_cast\"\nfix = \"f\"\npaths = [\"docs/**\"]\n";
    let file = RuleFile::parse(text, Path::new(".")).unwrap();
    let folder = Path::new(crate::fake_top::FAKE_TOP);
    let repo = crate::fake_copy::fake_copy(&["docs/readme.md"]);
    let files = ports_fakes::FakeFiles::new().with_file(folder.join("docs/readme.md"), "");
    let ports = crate::EnginePorts { repo: &repo, files: &files, ..crate::fake_ports::fake_ports() };
    let listed = [RelPath::new("docs/readme.md")];
    let got = no_file_rules_listed(&file, Some(folder), Ok(Some(&listed)), &|_| panic!("unexpected script listing"), ports);
    assert_eq!(got, vec![NoFileRule {
        rule: "casts".into(), engine: Engine::SwiftLint, why: "no file its engine checks".into(),
    }]);
}
