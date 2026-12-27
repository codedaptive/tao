// codechi:test zut

use super::read_refusal_overrides::read_refusal_overrides;
use crate::Problem;
use toml::de::DeTable;

#[test]
fn read_refusal_overrides_cases() {
    let cases = [
        (
            "records through links",
            "[refusal_overrides]\nrecords_through_links = true\n",
            vec![Problem {
                line: 2,
                col: 1,
                what: "`records_through_links` guards the user's home folder, so a rule file cannot set it".into(),
                fix: "Set it under [refusal_overrides] in your own ~/.config/cctao/config.toml, or remove it here.".into(),
            }],
        ),
        (
            "install record through links",
            "[refusal_overrides]\ninstall_record_through_links = true\n",
            vec![Problem {
                line: 2,
                col: 1,
                what: "`install_record_through_links` guards the user's home folder, so a rule file cannot set it".into(),
                fix: "Set it under [refusal_overrides] in your own ~/.config/cctao/config.toml, or remove it here.".into(),
            }],
        ),
        (
            "config through link",
            "[refusal_overrides]\nconfig_through_link = true\n",
            vec![Problem {
                line: 2,
                col: 1,
                what: "`config_through_link` guards the user's home folder, so a rule file cannot set it".into(),
                fix: "Set it under [refusal_overrides] in your own ~/.config/cctao/config.toml, or remove it here.".into(),
            }],
        ),
        (
            "unknown key",
            "[refusal_overrides]\nfrobnicate = true\n",
            vec![Problem {
                line: 2,
                col: 1,
                what: "unknown key `frobnicate` in [refusal_overrides]".into(),
                fix: "Remove it.".into(),
            }],
        ),
        (
            "non-boolean user setting",
            "[refusal_overrides]\nrecords_through_links = \"yes\"\n",
            vec![
                Problem {
                    line: 2,
                    col: 1,
                    what: "`records_through_links` guards the user's home folder, so a rule file cannot set it".into(),
                    fix: "Set it under [refusal_overrides] in your own ~/.config/cctao/config.toml, or remove it here."
                        .into(),
                },
                Problem {
                    line: 2,
                    col: 25,
                    what: "`records_through_links` must be a boolean, not string".into(),
                    fix: "Write `records_through_links` as a boolean.".into(),
                },
            ],
        ),
        ("absent table", "version = 1\n", vec![]),
        ("empty table", "[refusal_overrides]\n", vec![]),
        (
            "non-table",
            "refusal_overrides = 3\n",
            vec![Problem {
                line: 1,
                col: 21,
                what: "`refusal_overrides` must be a table of refusal settings, not integer".into(),
                fix: "Write `refusal_overrides` as a table of refusal settings.".into(),
            }],
        ),
    ];
    for (name, text, expected) in cases {
        let doc = DeTable::parse(text).unwrap();
        let mut problems = Vec::new();
        read_refusal_overrides(text, doc.get_ref(), &mut problems);
        assert_eq!(problems, expected, "{name}");
    }
}
