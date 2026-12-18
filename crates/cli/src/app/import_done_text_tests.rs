// codechi:test zut
use super::import_done_text::import_done_text;
use super::import_plan::ImportPlan;
use crate::ruff_import::pyproject::RuffCut;
use crate::ruff_import::settings::{ImportRules, NewRuffRule, RuleFileEdit, RuleGain};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn plan(settings: &str, old: &str, cut: bool, planned: ImportRules, tao_ruff: bool) -> ImportPlan {
    ImportPlan {
        rules: PathBuf::from("/p/tao.toml"),
        top: PathBuf::from("/p"),
        original: String::new(),
        edit: RuleFileEdit { text: String::new(), added: Vec::new() },
        planned,
        settings: PathBuf::from(settings),
        tao_ruff: tao_ruff.then(|| (PathBuf::from("/p/tao-ruff.toml"), String::new())),
        old: PathBuf::from(old),
        cut: cut.then(|| RuffCut { kept: String::new(), pieces: Vec::new() }),
    }
}

fn new_rule(id: &str) -> NewRuffRule {
    let id = id.to_string();
    NewRuffRule { id, check: String::new(), ignore: Vec::new(), per_file_ignores: BTreeMap::new(), config: None }
}

fn gain(id: &str, params: bool, config: bool) -> RuleGain {
    let ignore = if params { vec!["E501".to_string()] } else { Vec::new() };
    let config = config.then(|| "tao-ruff.toml".to_string());
    RuleGain { id: id.to_string(), from_set: false, ignore, per_file_ignores: BTreeMap::new(), config }
}

#[test]
fn import_done_text_rows() {
    let imports = Path::new("/h/.local/state/cctao/imports.jsonl");
    let renamed = ImportRules {
        new_rules: vec![new_rule("ruff-f"), new_rule("ruff-e")],
        gains: vec![gain("mine", true, false)],
        not_carried: vec!["ignore W291".to_string()],
        without_config: vec!["tm-python-unused-import".to_string(), "elsewhere".to_string()],
    };
    let gains = vec![gain("a", true, true), gain("b", false, true)];
    let cut = ImportRules { new_rules: Vec::new(), gains, not_carried: Vec::new(), without_config: Vec::new() };
    let mut per_file = gain("scoped", false, false);
    per_file.per_file_ignores.insert("test.py".into(), vec!["F401".into()]);
    let scoped = ImportRules { gains: vec![per_file], ..ImportRules::default() };
    let rows = [
        (
            plan("/p/.ruff.toml", "/p/.ruff.toml.old", false, scoped, true),
            "imported /p/.ruff.toml into /p/tao.toml: added no rules; params added to scoped\n\
             wrote /p/tao-ruff.toml\n\
             renamed /p/.ruff.toml to /p/.ruff.toml.old\n\
             recorded in /h/.local/state/cctao/imports.jsonl; cctao import ruff --restore puts the settings back\n",
        ),
        (
            plan("/p/ruff.toml", "/p/ruff.toml.old", false, renamed, true),
            "imported /p/ruff.toml into /p/tao.toml: added ruff-f, ruff-e; params added to mine\n\
             wrote /p/tao-ruff.toml\n\
             run without the kept settings in /p/tao-ruff.toml: tm-python-unused-import, elsewhere\n\
             renamed /p/ruff.toml to /p/ruff.toml.old\n\
             not carried (no imported rule's check covers it): ignore W291\n\
             recorded in /h/.local/state/cctao/imports.jsonl; cctao import ruff --restore puts the settings back\n",
        ),
        (
            plan("/p/pyproject.toml", "/p/pyproject.toml.ruff.old", true, cut, false),
            "imported /p/pyproject.toml into /p/tao.toml: added no rules; params added to a; config added to a, b\n\
             cut the [tool.ruff] tables of /p/pyproject.toml into /p/pyproject.toml.ruff.old\n\
             recorded in /h/.local/state/cctao/imports.jsonl; cctao import ruff --restore puts the settings back\n",
        ),
    ];
    for (plan, want) in rows {
        assert_eq!(import_done_text(&plan, imports), want, "{}", plan.settings.display());
    }
}
