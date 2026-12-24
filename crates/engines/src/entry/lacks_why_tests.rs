// codechi:test zut
use super::{lacks_why, Entry, Since, Uses};
use crate::markdownlint_cli2::MARKDOWNLINT;
use crate::ruff::RUFF;
use rules::RuleFile;
use std::path::Path;

#[test]
fn lacks_why_rows() {
    let entry = Entry {
        since: &[
            Since { what: "--all", version: "0.17.0", uses: Uses::Every },
            Since { what: "--broken", version: "9.x", uses: Uses::Every },
            Since { what: "E711", version: "0.18", uses: Uses::Check("E711") },
            Since { what: "--limit", version: "0.19", uses: Uses::Param("limit") },
            Since { what: "--config", version: "0.20", uses: Uses::Config },
        ],
        ..RUFF
    };
    let text = "version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E712'\nfix = 'f'\n";
    let plain = RuleFile::parse(text, Path::new(".")).unwrap().rules.remove(0);
    let mut check = plain.clone();
    check.check = "E711".into();
    let mut param = plain.clone();
    param.params.insert("limit".into(), 1.into());
    let mut config = plain.clone();
    config.config = Some("ruff.toml".into());
    let every = Some("ruff 0.9 lacks --all, which cctao uses for this rule; install ruff 0.17.0 or later");
    for (name, rule, version, want) in [
        ("below", Some(&plain), Some("0.9"), every),
        ("first", Some(&check), Some("0.9"), every),
        ("no rule below", None, Some("0.9"), every),
        ("no rule equal", None, Some("0.17.0"), None),
        ("equal", Some(&plain), Some("0.17.0"), None),
        ("patch above", Some(&plain), Some("0.17.1"), None),
        ("padded", Some(&plain), Some("0.17"), None),
        ("suffix", Some(&plain), Some("0.16.0-dev"), None),
        ("unread", Some(&check), None, None),
        ("skip unreadable minimum", Some(&check), Some("0.17.1"), Some("ruff 0.17.1 lacks E711, which cctao uses for this rule; install ruff 0.18 or later")),
        ("check", Some(&check), Some("0.17"), Some("ruff 0.17 lacks E711, which cctao uses for this rule; install ruff 0.18 or later")),
        ("param", Some(&param), Some("0.17"), Some("ruff 0.17 lacks --limit, which cctao uses for this rule; install ruff 0.19 or later")),
        ("config", Some(&config), Some("0.17"), Some("ruff 0.17 lacks --config, which cctao uses for this rule; install ruff 0.20 or later")),
    ] {
        assert_eq!(lacks_why(&entry, rule, version).as_deref(), want, "{name}");
    }
    let missing = Some("markdownlint 0.17.0 lacks MD059, which cctao uses for this rule; install markdownlint 0.18.0 or later");
    let exact = Entry { rule_alias: super::no_alias, ..MARKDOWNLINT };
    for (entry, check, version, want) in [
        (&MARKDOWNLINT, "MD059", "0.17.0", missing),
        (&MARKDOWNLINT, "descriptive-link-text", "0.17.0", missing),
        (&MARKDOWNLINT, "md059", "0.17.0", missing),
        (&MARKDOWNLINT, "descriptive-link-text", "0.18.0", None),
        (&exact, "descriptive-link-text", "0.17.0", None),
    ] {
        let text = format!("version = 1\n[[rule]]\nid = 'r'\nengine = 'markdownlint'\ncheck = '{check}'\nfix = 'f'\n");
        let file = RuleFile::parse(&text, Path::new(".")).unwrap();
        assert_eq!(lacks_why(entry, Some(&file.rules[0]), Some(version)).as_deref(), want, "{check} {version}");
    }
}
