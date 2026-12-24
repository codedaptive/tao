// codechi:test zut
//! ZUT for loosened_json.rs: the object for literal entries of thirteen loosening kinds, all but a dropped expiry (see
//! `every_kind`), absent before and after left out, `who` an object or null, `why` and `approval` only where an entry
//! has them. RuleNotApplicable also comes from a real rule file and is covered by the RIT
//! `rules_loosened_rule_not_applicable`. SetOlder is covered only by ZUTs (these, and rules' own
//! set_loosenings_tests.rs), because only version 1 of each set exists.

use super::loosened_json;
use super::loosened_text_tests::every_kind;
use serde_json::json;
use std::path::Path;

#[test]
fn every_loosening_serializes_to_a_value() {
    use rules::LooseningKind::*;

    for (kind, before, after) in [
        (RuleGone, None, None),
        (RuleNotApplicable, None, Some("missing parameter")),
        (SeverityLowered, Some("error"), Some("warning")),
        (PathRemoved, Some("src/**"), None),
        (PathsLimited, None, Some("src/**")),
        (ExcludeAdded, None, Some("gen/**")),
        (KitRemoved, Some("cli"), None),
        (KitsLimited, None, Some("core")),
        (OutsideKitAdded, None, Some("vendor")),
        (ExceptionAdded, None, Some("a.py")),
        (ExpiryLater, Some("2026-01-01"), Some("2027-01-01")),
        (SetDropped, Some("1"), None),
        (SetOlder, Some("2"), Some("1")),
        (ThresholdRaised, Some("max_lines = 10"), Some("max_lines = 20")),
        (AllowAdded, None, Some("unwrap_used")),
        (ParamsChanged, Some("style = \"strict\""), None),
        (CheckChanged, Some("E1"), Some("E2")),
        (EngineChanged, Some("ruff"), Some("pylint")),
        (ConfigChanged, Some("ruff.toml"), None),
        (CheckFileChanged, None, Some("check.yml")),
        (ConfigFileChanged, None, Some("ruff.toml")),
        (KindToSecurity, Some("quality"), Some("security")),
        (OnlyWithBaseAdded, None, None),
        (KitChanged, Some("src/**"), Some("lib/**")),
        (ApprovalsWeakened, Some("signature"), Some("author")),
        (SettingsWinChanged, Some("project"), Some("tao")),
    ] {
        let loosening = rules::Loosening {
            kind,
            about: "example".into(),
            before: before.map(str::to_owned),
            after: after.map(str::to_owned),
        };
        let entry = super::loosening_entry::LooseningEntry {
            loosening,
            who: None,
            why: None,
            approval: None,
        };
        let value = loosened_json(Path::new("/repo/tao.toml"), "main", &[entry]);
        let object = &value["loosened"][0];
        assert_eq!(object.get("before"), before.map(|text| json!(text)).as_ref(), "{kind:?}: before");
        assert_eq!(object.get("after"), after.map(|text| json!(text)).as_ref(), "{kind:?}: after");
    }
}

#[test]
fn every_kind_with_only_the_values_it_has() {
    let value = loosened_json(Path::new("/repo/tao.toml"), "main", &every_kind());
    let nc = "not committed";
    assert_eq!(
        value,
        json!({
            "rule_file": "/repo/tao.toml",
            "base": "main",
            "count": 13,
            "loosened": [
                {"kind": "rule_gone", "about": "r1",
                 "who": {"commit": "0123456789abcdef0123456789abcdef01234567", "author": "Ana <ana@example.com>"}},
                {"kind": "rule_not_applicable", "about": "r2", "after": "needs param max", "who": null, "why": nc},
                {"kind": "severity_lowered", "about": "r3", "before": "error", "after": "warning", "who": null, "why": nc},
                {"kind": "path_removed", "about": "r4", "before": "src/**", "who": null, "why": nc},
                {"kind": "paths_limited", "about": "r5", "after": "a/**, b/**", "who": null, "why": nc},
                {"kind": "exclude_added", "about": "r6", "after": "gen/**", "who": null, "why": nc},
                {"kind": "kit_removed", "about": "r7", "before": "core", "who": null, "why": nc},
                {"kind": "kits_limited", "about": "r8", "after": "core, cli", "who": null, "why": nc},
                {"kind": "outside_kit_added", "about": "r9", "after": "vendor", "who": null, "why": nc},
                {"kind": "exception_added", "about": "r10", "after": "old.rs (E1)",
                 "who": {"commit": "fedcba9876543210fedcba9876543210fedcba98", "author": "Ben <ben@example.com>"},
                 "approval": "verified"},
                {"kind": "expiry_later", "about": "r11", "before": "2026-01-01", "after": "2027-01-01", "who": null,
                 "why": nc, "approval": "not verified: not committed"},
                {"kind": "set_dropped", "about": "standard", "before": "1", "who": null, "why": nc},
                {"kind": "set_older", "about": "house", "before": "2", "after": "1", "who": null,
                 "why": "made across several commits or in a merge"},
            ],
        })
    );
}
