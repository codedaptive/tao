// codechi:test rit
use super::{tao_silencers, Silencer, SilencerSource};
use rules::RuleFile;
use std::path::Path;

#[test]
fn tao_silencers_collects_and_deduplicates() {
    let text = r#"
version = 1
[[rule]]
id = "first"
engine = "ruff"
check = "E"
fix = "f"
params = { ignore = ["E711", "F401"], per_file_ignores = { "src/*" = ["F401", "E7"] } }
[[rule]]
id = "other"
engine = "clippy"
check = "foo"
fix = "f"
params = { ignore = ["OTHER"] }
[[rule]]
id = "second"
engine = "ruff"
check = "F"
fix = "f"
params = { ignore = ["E711", "E501"], per_file_ignores = { "src/*" = ["E7", "F841"], "tests/*" = ["S101"] } }
"#;
    let rules = RuleFile::parse(text, Path::new("/p")).unwrap();
    let rows = [
        ("empty", &rules.rules[..0], vec![]),
        ("ordered and merged", &rules.rules[..], vec![
            Silencer { source: SilencerSource::Tao, file: None, setting: "ignore".into(), glob: None, selectors: vec!["E711".into()] },
            Silencer { source: SilencerSource::Tao, file: None, setting: "ignore".into(), glob: None, selectors: vec!["F401".into()] },
            Silencer { source: SilencerSource::Tao, file: None, setting: "ignore".into(), glob: None, selectors: vec!["E501".into()] },
            Silencer { source: SilencerSource::Tao, file: None, setting: "per_file_ignores".into(), glob: Some("src/*".into()), selectors: vec!["F401".into(), "E7".into(), "F841".into()] },
            Silencer { source: SilencerSource::Tao, file: None, setting: "per_file_ignores".into(), glob: Some("tests/*".into()), selectors: vec!["S101".into()] },
        ]),
    ];
    for (name, input, expected) in rows {
        assert_eq!(tao_silencers(input), expected, "{name}");
    }
}
