// codechi:test zut

use super::revive_without_rules;
use super::SettingValue::{self, Bool, List, Null, Number, Other, Text};

fn text(written: &str) -> SettingValue {
    Text(written.to_string())
}

#[rustfmt::skip]
#[test]
fn revive_without_rules_names_the_first_setting_that_drops_the_default_rules() {
    let severity = || ("linters.settings.revive.severity", text("warning"));
    let rows = [
        ("no settings", "revive", vec![], None),
        ("severity", "revive", vec![severity()], Some("linters.settings.revive.severity")),
        ("open files", "revive", vec![("linters.settings.revive.max-open-files", Number(100.0))], Some("linters.settings.revive.max-open-files")),
        ("confidence", "revive", vec![("linters.settings.revive.confidence", Number(0.5))], Some("linters.settings.revive.confidence")),
        ("negative confidence", "revive", vec![("linters.settings.revive.confidence", Number(-1.0))], Some("linters.settings.revive.confidence")),
        ("zero confidence", "revive", vec![("linters.settings.revive.confidence", Number(0.0))], None),
        ("default rules off alone", "revive", vec![("linters.settings.revive.enable-default-rules", Bool(false))], None),
        ("empty severity", "revive", vec![("linters.settings.revive.severity", text(""))], None),
        ("null severity", "revive", vec![("linters.settings.revive.severity", Null)], None),
        ("empty rules", "revive", vec![("linters.settings.revive.rules", List(vec![]))], None),
        ("a zero, then two others", "revive", vec![("linters.settings.revive.confidence", Number(0.0)), severity(), ("linters.settings.revive.max-open-files", Number(100.0))], Some("linters.settings.revive.severity")),
        ("severity with the default rules off", "revive", vec![("linters.settings.revive.enable-default-rules", Bool(false)), severity()], Some("linters.settings.revive.severity")),
        ("severity with the default rules", "revive", vec![severity(), ("linters.settings.revive.enable-default-rules", Bool(true))], None),
        ("severity with all rules", "revive", vec![severity(), ("linters.settings.revive.enable-all-rules", Bool(true))], None),
        ("another linter checked", "staticcheck", vec![severity()], None),
        ("second linter", "staticcheck,revive", vec![severity()], Some("linters.settings.revive.severity")),
        ("another linter's setting", "revive", vec![("linters.settings.gosec.severity", text("low"))], None),
        ("mixed case", "revive", vec![("Linters.Settings.Revive.Severity", text("warning"))], Some("Linters.Settings.Revive.Severity")),
        ("mixed case default rules", "revive", vec![severity(), ("linters.settings.revive.Enable-Default-Rules", Bool(true))], None),
        ("nested key alone", "revive", vec![("linters.settings.revive.rules.name", text("x"))], None),
        ("rules list", "revive", vec![("linters.settings.revive.rules", List(vec![None]))], Some("linters.settings.revive.rules")),
        ("rules mapping", "revive", vec![("linters.settings.revive.rules", Other)], Some("linters.settings.revive.rules")),
    ];
    let failed: Vec<String> = rows
        .into_iter()
        .filter_map(|(case, check, settings, want)| {
            let settings: Vec<(Vec<String>, SettingValue)> =
                settings.into_iter().map(|(path, value)| (path.split('.').map(String::from).collect(), value)).collect();
            let got = revive_without_rules(&settings, check);
            (got.as_deref() != want).then(|| format!("{case}: got {got:?}, wanted {want:?}"))
        })
        .collect();
    assert!(failed.is_empty(), "failed rows: {failed:#?}");
}
