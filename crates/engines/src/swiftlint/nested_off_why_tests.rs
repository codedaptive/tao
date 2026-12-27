// codechi:test zut
use super::nested_off_why;
use ports::FileError;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[test]
fn nested_off_why_cases() {
    enum Want {
        Exact(Option<String>),
        Entries(Vec<(&'static str, &'static str)>),
        Unreadable,
    }
    use Want::{Entries, Exact, Unreadable};

    let folder = Path::new("/repo");
    let sub = Path::new("Sub").join(".swiftlint.yml");
    let a = Path::new("A").join(".swiftlint.yml");
    let disabled = format!("{}: line 2: `disabled_rules` turns off `force_cast`, and swiftlint applies a nested config's `disabled_rules` even under --only-rule; exceptions go in the rule file", sub.display());
    let rows: Vec<(&str, &[&str], &[(&str, &str)], Want)> = vec![
        ("nested disabled_rules", &["Sub/Cast.swift"], &[("Sub/.swiftlint.yml", "disabled_rules:\n  - force_cast\n")], Exact(Some(disabled.clone()))),
        ("flow disabled_rules", &["Sub/Cast.swift"], &[("Sub/.swiftlint.yml", "disabled_rules: [force_cast]\n")], Exact(Some(format!("{}: line 1: `disabled_rules` turns off `force_cast`, and swiftlint applies a nested config's `disabled_rules` even under --only-rule; exceptions go in the rule file", sub.display())))),
        ("second block item", &["Sub/Cast.swift"], &[("Sub/.swiftlint.yml", "disabled_rules:\n  - todo\n  - force_cast\n")], Exact(Some(format!("{}: line 3: `disabled_rules` turns off `force_cast`, and swiftlint applies a nested config's `disabled_rules` even under --only-rule; exceptions go in the rule file", sub.display())))),
        ("second flow item", &["Sub/Cast.swift"], &[("Sub/.swiftlint.yml", "disabled_rules: [todo, force_cast]\n")], Exact(Some(format!("{}: line 1: `disabled_rules` turns off `force_cast`, and swiftlint applies a nested config's `disabled_rules` even under --only-rule; exceptions go in the rule file", sub.display())))),
        ("permission denied", &["Sub/Cast.swift"], &[], Exact(Some(format!("{}: cctao cannot read it: permission denied; exceptions go in the rule file", sub.display())))),
        ("config is a folder", &["Sub/Cast.swift"], &[], Exact(None)),
        ("quoted item", &["Sub/Cast.swift"], &[("Sub/.swiftlint.yml", "disabled_rules:\n  - \"force_cast\"\n")], Exact(Some(disabled.clone()))),
        ("scalar", &["Sub/Cast.swift"], &[("Sub/.swiftlint.yml", "disabled_rules: force_cast\n")], Exact(Some(format!("{}: line 1: `disabled_rules` turns off `force_cast`, and swiftlint applies a nested config's `disabled_rules` even under --only-rule; exceptions go in the rule file", sub.display())))),
        ("other rule", &["Sub/Cast.swift"], &[("Sub/.swiftlint.yml", "disabled_rules:\n  - todo\n")], Entries(vec![("Sub/.swiftlint.yml", "disables todo; cctao cannot tell whether one is another name SwiftLint accepts for force_cast, so files under Sub may not be checked for it")])),
        ("ordered names", &["Sources/App/x.swift"], &[("Sources/App/.swiftlint.yml", "disabled_rules: [b, 'a', \"c\"]\n")], Entries(vec![("Sources/App/.swiftlint.yml", "disables b, a, c; cctao cannot tell whether one is another name SwiftLint accepts for force_cast, so files under Sources/App may not be checked for it")])),
        ("ordered configs", &["Sources/App/x.swift"], &[("Sources/.swiftlint.yml", "disabled_rules: b\n"), ("Sources/App/.swiftlint.yml", "disabled_rules: a\n")], Entries(vec![("Sources/.swiftlint.yml", "disables b; cctao cannot tell whether one is another name SwiftLint accepts for force_cast, so files under Sources may not be checked for it"), ("Sources/App/.swiftlint.yml", "disables a; cctao cannot tell whether one is another name SwiftLint accepts for force_cast, so files under Sources/App may not be checked for it")])),
        ("entry then refusal", &["Sources/App/x.swift"], &[("Sources/.swiftlint.yml", "disabled_rules: b\n"), ("Sources/App/.swiftlint.yml", "disabled_rules: force_cast\n")], Exact(Some(format!("{}: line 1: `disabled_rules` turns off `force_cast`, and swiftlint applies a nested config's `disabled_rules` even under --only-rule; exceptions go in the rule file", Path::new("Sources/App/.swiftlint.yml").display())))),
        ("root config", &["Sub/Cast.swift"], &[(".swiftlint.yml", "disabled_rules:\n  - force_cast\n")], Exact(None)),
        ("two levels up", &["Sub/Deep/Cast.swift"], &[("Sub/.swiftlint.yml", "disabled_rules:\n  - force_cast\n")], Exact(Some(disabled.clone()))),
        ("nested only_rules", &["Sub/Cast.swift"], &[("Sub/.swiftlint.yml", "only_rules:\n  - todo\n")], Exact(None)),
        ("unreadable", &["Sub/Cast.swift"], &[("Sub/.swiftlint.yml", "disabled_rules: [force_cast\n")], Unreadable),
        ("child_config", &["Sub/Cast.swift"], &[("Sub/.swiftlint.yml", "child_config: extra.yml\n")], Exact(Some(format!("{}: line 1: `child_config` brings in a config cctao does not read, which could turn off `force_cast`; exceptions go in the rule file", sub.display())))),
        ("parent_config", &["Sub/Cast.swift"], &[("Sub/.swiftlint.yml", "parent_config: ../base.yml\n")], Exact(Some(format!("{}: line 1: `parent_config` brings in a config cctao does not read, which could turn off `force_cast`; exceptions go in the rule file", sub.display())))),
        ("null config", &["Sub/Cast.swift"], &[("Sub/.swiftlint.yml", "child_config: null\nparent_config: ~\n")], Exact(None)),
        ("document order", &["Sub/Cast.swift"], &[("Sub/.swiftlint.yml", "child_config: extra.yml\ndisabled_rules:\n  - force_cast\n")], Exact(Some(format!("{}: line 1: `child_config` brings in a config cctao does not read, which could turn off `force_cast`; exceptions go in the rule file", sub.display())))),
        ("sorted configs", &["B/x.swift", "A/y.swift"], &[("B/.swiftlint.yml", "disabled_rules:\n  - force_cast\n"), ("A/.swiftlint.yml", "disabled_rules:\n  - force_cast\n")], Exact(Some(format!("{}: line 2: `disabled_rules` turns off `force_cast`, and swiftlint applies a nested config's `disabled_rules` even under --only-rule; exceptions go in the rule file", a.display())))),
        ("uncovered config", &["Sub/Cast.swift"], &[("Other/.swiftlint.yml", "disabled_rules:\n  - force_cast\n")], Exact(None)),
        ("non-plain component", &["Sub/../Other/Cast.swift"], &[("Sub/.swiftlint.yml", "disabled_rules:\n  - force_cast\n"), ("Other/.swiftlint.yml", "disabled_rules:\n  - force_cast\n")], Exact(None)),
        ("no configs", &["Sub/Cast.swift"], &[], Exact(None)),
    ];
    let mut failed = Vec::new();
    for (name, covered, configs, want) in rows {
        let covered: Vec<PathBuf> = covered.iter().map(|path| PathBuf::from(*path)).collect();
        let configs: HashMap<PathBuf, &str> = configs.iter().map(|(path, text)| (folder.join(path), *text)).collect();
        let got = nested_off_why(&covered, "force_cast", folder, &|path| {
            if path == folder.join(&sub) {
                match name {
                    "permission denied" => return Err(FileError::Other("permission denied".into())),
                    "config is a folder" => return Err(FileError::NotAFile),
                    _ => {}
                }
            }
            configs.get(path).map(|text| (*text).to_string()).ok_or(FileError::NotFound)
        });
        let ok = match want {
            Exact(expected) => got == match expected { Some(why) => Err(why), None => Ok(vec![]) },
            Entries(entries) => got == Ok(entries.into_iter().map(|(path, why)| (rules::RelPath::new(path), why.into())).collect()),
            Unreadable => got.as_ref().err().is_some_and(|why| {
                why.starts_with(&format!("{}: line ", sub.display()))
                    && why.contains(": cctao cannot read it: ")
                    && why.ends_with("; exceptions go in the rule file")
            }),
        };
        if !ok {
            eprintln!("{name}: got {got:?}");
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[cfg(windows)]
#[test]
fn windows_entry_path_and_folder_use_forward_slashes() {
    let covered = [PathBuf::from("Sources\\App\\x.swift")];
    let folder = Path::new("C:\\repo");
    let got = nested_off_why(&covered, "force_cast", folder, &|path| {
        if path == folder.join("Sources\\App\\.swiftlint.yml") {
            Ok("disabled_rules: a\n".into())
        } else {
            Err(FileError::NotFound)
        }
    });
    assert_eq!(got, Ok(vec![(rules::RelPath::new("Sources/App/.swiftlint.yml"), "disables a; cctao cannot tell whether one is another name SwiftLint accepts for force_cast, so files under Sources/App may not be checked for it".into())]));
}
