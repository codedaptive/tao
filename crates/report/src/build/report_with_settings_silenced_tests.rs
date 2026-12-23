// codechi:test zut
use crate::{Counts, Report, RuleCount, RuleRecord, RuleState, SettingsSilencer, SettingsSource, Silenced};
use rules::{Engine, Exception, Finding, Kind, RelPath, Rule, RuleFile, Severity};
use std::path::PathBuf;

#[test]
fn with_settings_silenced_replaces_contributions_and_keeps_watch_out_of_report_counts() {
    let mut rules = RuleFile::new(PathBuf::from("."));
    let mut watch = Rule::new("watch", Engine::Ruff, "W");
    watch.severity = Severity::Watch;
    rules.rules = vec![Rule::new("ordinary", Engine::Ruff, "S"), watch];
    let entry = |rule: &str, n| SettingsSilencer {
        source: SettingsSource::Project, file: "pyproject.toml".into(), setting: "ignore".into(),
        entry: rule.into(), rule: rule.into(), silenced: n,
    };
    let record = |rule: &str, n| RuleRecord {
        rule: rule.into(), engine: Engine::Ruff, severity: "warning".into(), state: RuleState::Ran,
        why: None, findings: vec![], silenced: n,
    };
    let baseline = Report {
        silenced: vec![Silenced {
            finding: Finding::new("ordinary", (Engine::Ruff, Kind::Quality, Severity::Warning),
                RelPath::new("a.py"), 1, None, "violation", "fix"),
            exception: Exception::new("ordinary", "a.py", "reason", "maintainer"),
        }],
        exceptions_in_force: 1, counts: Counts { silenced: 1, ..Counts::default() },
        silenced_by_rule: vec![RuleCount { rule: "ordinary".into(), count: 1 }],
        record: vec![record("ordinary", 1), record("watch", 0)], ..Report::default()
    };
    let entries = vec![entry("ordinary", 3), entry("watch", 2), entry("ordinary", 0)];
    let rows = [
        ("empty", vec![vec![]], vec![], 1, 1, 1, 0),
        ("mixed", vec![entries.clone()], vec![entry("ordinary", 3), entry("watch", 2)], 4, 3, 4, 2),
        ("cleared", vec![entries.clone(), vec![]], vec![], 1, 1, 1, 0),
        ("same rule", vec![vec![entry("ordinary", 2), entry("ordinary", 1)]],
         vec![entry("ordinary", 2), entry("ordinary", 1)], 4, 3, 4, 0),
        ("repeated", vec![entries.clone(), entries.clone()], vec![entry("ordinary", 3), entry("watch", 2)], 4, 3, 4, 2),
        ("replaced", vec![entries, vec![entry("ordinary", 1)]], vec![entry("ordinary", 1)], 2, 2, 2, 0),
    ];
    for (case, applications, expected, silenced, in_force, ordinary, watch) in rows {
        let report = applications.into_iter().fold(baseline.clone(), |r, list| r.with_settings_silenced(&rules, list));
        assert_eq!(report.settings_silenced, expected, "{case}");
        assert_eq!((report.counts.silenced, report.exceptions_in_force), (silenced, in_force), "{case}");
        assert_eq!(report.silenced_by_rule, vec![RuleCount { rule: "ordinary".into(), count: ordinary }], "{case}");
        assert_eq!(report.record, vec![record("ordinary", ordinary), record("watch", watch)], "{case}");
        assert_eq!(report.silenced, baseline.silenced, "{case}");
    }
}

#[test]
fn with_settings_silenced_orders_known_then_unknown_rule_counts() {
    let mut rules = RuleFile::new(PathBuf::from("."));
    rules.rules = vec![Rule::new("z", Engine::Ruff, "Z"), Rule::new("a", Engine::Ruff, "A")];
    let entry = |rule: &str, silenced| SettingsSilencer {
        source: SettingsSource::Tao, file: "tao.toml".into(), setting: "ignore".into(),
        entry: rule.into(), rule: rule.into(), silenced,
    };
    let report = Report::default().with_settings_silenced(&rules, vec![
        entry("unknown-z", 2), entry("a", 1), entry("z", 3), entry("unknown-a", 4),
    ]);
    assert_eq!(report.silenced_by_rule, vec![
        RuleCount { rule: "z".into(), count: 3 }, RuleCount { rule: "a".into(), count: 1 },
        RuleCount { rule: "unknown-a".into(), count: 4 }, RuleCount { rule: "unknown-z".into(), count: 2 },
    ]);
    assert_eq!((report.counts.silenced, report.exceptions_in_force), (10, 4));
    assert!(report.record.is_empty());
    let mut stale = report;
    stale.exceptions_in_force = 1;
    stale.record = vec![RuleRecord {
        rule: "z".into(), engine: Engine::Ruff, severity: "warning".into(), state: RuleState::Ran,
        why: None, findings: vec![], silenced: 2,
    }];
    let cleared = stale.with_settings_silenced(&rules, vec![]);
    assert_eq!((cleared.exceptions_in_force, cleared.record[0].silenced), (0, 0), "stale counts");
}
