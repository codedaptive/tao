// codechi:test zut
use super::{silenced_of, SettingsSilenced, SilencedHit, Silencer, SilencerSource};
use rules::RelPath;
use std::path::{Path, PathBuf};

fn silencer(source: SilencerSource, setting: &str, glob: Option<&str>, selector: &str) -> Silencer {
    Silencer {
        source,
        file: (source == SilencerSource::Project).then(|| PathBuf::from("/repo/ruff.toml")),
        setting: setting.into(),
        glob: glob.map(str::to_owned),
        selectors: vec![selector.into()],
    }
}

fn hit(rule: &str, code: &str, path: &str, project_side: bool) -> SilencedHit {
    SilencedHit { rule: rule.into(), code: code.into(), path: RelPath::new(path), project_side }
}

fn entry(source: SilencerSource, setting: &str, value: &str, rule: &str, count: usize) -> SettingsSilenced {
    SettingsSilenced {
        source,
        file: PathBuf::from(if source == SilencerSource::Project { "/repo/ruff.toml" } else { "tao.toml" }),
        setting: setting.into(), entry: value.into(), rule: rule.into(), silenced: count,
    }
}

#[test]
fn silenced_of_attributes_missing_hits_in_silencer_and_rule_order() {
    let project = silencer(SilencerSource::Project, "lint.ignore", None, "E741");
    let tao = silencer(SilencerSource::Tao, "ignore", None, "E711");
    let per_file = silencer(SilencerSource::Project, "lint.per-file-ignores", Some("tests/*"), "F401");
    let broad = silencer(SilencerSource::Tao, "ignore", None, "E7");
    let rows = [
        ("project then tao", vec![hit("E7", "E711", "main.py", true), hit("E7", "E741", "main.py", true)], vec![project.clone()], vec![tao.clone()], true, vec![entry(SilencerSource::Project, "lint.ignore", "E741", "E7", 1), entry(SilencerSource::Tao, "ignore", "E711", "E7", 1)]),
        ("tao side excludes project", vec![hit("E7", "E741", "main.py", false)], vec![project.clone()], vec![tao], true, vec![]),
        ("matching glob", vec![hit("ruff-project", "F401", "tests/test_a.py", true)], vec![per_file.clone()], vec![], true, vec![entry(SilencerSource::Project, "lint.per-file-ignores", "tests/*", "ruff-project", 1)]),
        ("nonmatching glob", vec![hit("ruff-project", "F401", "tests/test_a.py", true)], vec![per_file.clone()], vec![], false, vec![]),
        ("glob not asked for another code", vec![hit("E7", "E741", "main.py", true)], vec![per_file], vec![], true, vec![]),
        ("count hits", vec![hit("E7", "E741", "a.py", true), hit("E7", "E741", "b.py", true)], vec![project.clone()], vec![], true, vec![entry(SilencerSource::Project, "lint.ignore", "E741", "E7", 2)]),
        ("project wins first", vec![hit("E7", "E741", "main.py", true)], vec![project], vec![broad.clone()], true, vec![entry(SilencerSource::Project, "lint.ignore", "E741", "E7", 1)]),
        ("rule first-hit order", vec![hit("second", "E741", "a.py", false), hit("first", "E711", "b.py", false)], vec![], vec![broad], true, vec![entry(SilencerSource::Tao, "ignore", "E7", "second", 1), entry(SilencerSource::Tao, "ignore", "E7", "first", 1)]),
    ];
    for (name, hits, project, tao, matches, expected) in rows {
        let mut glob = |_: &Silencer, _: &RelPath| {
            assert_ne!(name, "glob not asked for another code", "{name}");
            matches
        };
        assert_eq!(silenced_of(&hits, &project, &tao, Path::new("tao.toml"), &mut glob), expected, "{name}");
    }
}
