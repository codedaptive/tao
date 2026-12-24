// codechi:test zut

use super::bidichk_subset;
use super::SettingValue::{self, Bool, Null, Text};

fn all_nine(value: bool) -> Vec<(&'static str, SettingValue)> {
    vec![
        ("linters.settings.bidichk.left-to-right-embedding", Bool(value)),
        ("linters.settings.bidichk.right-to-left-embedding", Bool(value)),
        ("linters.settings.bidichk.pop-directional-formatting", Bool(value)),
        ("linters.settings.bidichk.left-to-right-override", Bool(value)),
        ("linters.settings.bidichk.right-to-left-override", Bool(value)),
        ("linters.settings.bidichk.left-to-right-isolate", Bool(value)),
        ("linters.settings.bidichk.right-to-left-isolate", Bool(value)),
        ("linters.settings.bidichk.first-strong-isolate", Bool(value)),
        ("linters.settings.bidichk.pop-directional-isolate", Bool(value)),
    ]
}

#[rustfmt::skip]
#[test]
fn bidichk_subset_names_a_true_key_that_leaves_the_others_out() {
    let one = |value| vec![("linters.settings.bidichk.right-to-left-override", value)];
    let mut first_off = all_nine(true);
    first_off[0].1 = Bool(false);
    let rows = [
        ("one true", "bidichk", one(Bool(true)), Some("linters.settings.bidichk.right-to-left-override")),
        ("all nine true", "bidichk", all_nine(true), None),
        ("all nine false", "bidichk", all_nine(false), None),
        ("one false", "bidichk", one(Bool(false)), None),
        ("one null", "bidichk", one(Null), None),
        ("eight true and one false", "bidichk", first_off, Some("linters.settings.bidichk.right-to-left-embedding")),
        ("a text", "bidichk", one(Text("yes".to_string())), Some("linters.settings.bidichk.right-to-left-override")),
        ("another linter checked", "staticcheck", one(Bool(true)), None),
        ("second linter", "staticcheck,bidichk", one(Bool(true)), Some("linters.settings.bidichk.right-to-left-override")),
        ("mixed case", "bidichk", vec![("Linters.Settings.BidiChk.Right-To-Left-Override", Bool(true))], Some("Linters.Settings.BidiChk.Right-To-Left-Override")),
        ("another linter's key", "bidichk", vec![("linters.settings.gosec.right-to-left-override", Bool(true))], None),
    ];
    let failed: Vec<String> = rows
        .into_iter()
        .filter_map(|(case, check, settings, want)| {
            let settings: Vec<(Vec<String>, SettingValue)> =
                settings.into_iter().map(|(path, value)| (path.split('.').map(String::from).collect(), value)).collect();
            let got = bidichk_subset(&settings, check);
            (got.as_deref() != want).then(|| format!("{case}: got {got:?}, wanted {want:?}"))
        })
        .collect();
    assert!(failed.is_empty(), "failed rows: {failed:#?}");
}
