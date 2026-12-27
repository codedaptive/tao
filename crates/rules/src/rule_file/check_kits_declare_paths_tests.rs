// codechi:test zut

use super::check_kits_declare_paths::check_kits_declare_paths;
use toml::de::DeTable;

#[test]
fn named_kits_must_declare_paths() {
    let rows = [
        (
            "no paths key",
            "[[rule]]\nid = 'r'\n  kits = ['none']\n[kits.none]\n",
            Some((3, 3, "rule \"r\" is limited to kits that declare no paths, so it checks nothing", Some("Give one of its kits paths, or remove `kits` from rule \"r\"."))),
        ),
        (
            "empty paths",
            "[[rule]]\nid = 'r'\nkits = ['none']\n[kits.none]\npaths = []\n",
            Some((3, 1, "rule \"r\" is limited to kits that declare no paths, so it checks nothing", Some("Give one of its kits paths, or remove `kits` from rule \"r\"."))),
        ),
        (
            "one kit has paths",
            "[[rule]]\nid = 'r'\nkits = ['none', 'core']\n[kits.none]\npaths = []\n[kits.core]\npaths = ['src/**']\n",
            None,
        ),
        (
            "unnamed placeholder",
            "[[rule]]\nid = 'r'\nkits = ['core']\n[kits.none]\n[kits.core]\npaths = ['src/**']\n",
            None,
        ),
        (
            "outside kits",
            "[[rule]]\nid = 'r'\noutside_kits = ['none']\n[kits.none]\n",
            None,
        ),
        (
            "refused glob",
            "[[rule]]\nid = 'r'\nkits = ['core']\n[kits.core]\npaths = ['src/[a.rs']\n",
            None,
        ),
        (
            "undefined kit",
            "[[rule]]\nid = 'r'\nkits = ['none', 'missing']\n[kits.none]\n",
            None,
        ),
        (
            "no string id",
            "[[rule]]\nid = 3\nkits = ['none']\n[kits.none]\n",
            Some((3, 1, "[[rule]] is limited", None)),
        ),
        (
            "non-table kit",
            "[[rule]]\nid = 'r'\nkits = ['core']\n[kits]\ncore = 3\n",
            None,
        ),
    ];
    for (label, text, expected) in rows {
        let doc = DeTable::parse(text).unwrap();
        let root = doc.get_ref();
        let item = &root.get("rule").unwrap().get_ref().as_array().unwrap()[0];
        let table = item.get_ref().as_table().unwrap();
        let mut out = Vec::new();
        assert_eq!(check_kits_declare_paths(text, root, table, &mut out), expected.is_some(), "{label}");
        if let Some((line, col, what, fix)) = expected {
            assert_eq!(out.len(), 1, "{label}: {out:?}");
            assert_eq!((out[0].line, out[0].col), (line, col), "{label}");
            if let Some(fix) = fix {
                assert_eq!(out[0].what, what, "{label}");
                assert_eq!(out[0].fix, fix, "{label}");
            } else {
                assert!(out[0].what.starts_with(what), "{label}: {:?}", out[0]);
            }
        } else {
            assert!(out.is_empty(), "{label}: {out:?}");
        }
    }
}
