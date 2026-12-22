// codechi:test zut
use super::options_files;
use crate::fake_top::FAKE_TOP;
use crate::types::Stop;
use ports::FileError;
use ports_fakes::FakeFiles;
use std::path::Path;

enum Lib {
    Folder,
    Unreadable,
}

enum Expected {
    Chains(Vec<Vec<(&'static str, &'static str)>>),
    Failed(&'static str),
    NotAvailable(&'static [&'static str]),
    Unlisted,
}

#[test]
fn options_files_cases() {
    use Lib::{Folder, Unreadable};
    let cases = [
        ("nearest governing file", Folder, vec![("analysis_options.yaml", "outer\n"), ("repo/analysis_options.yaml", "near\n")], vec![],
            Expected::Chains(vec![vec![("repo/analysis_options.yaml", "near\n")]])),
        ("nested path order and hidden folder", Folder, vec![("repo/analysis_options.yaml", "root\n"), ("repo/lib/z/analysis_options.yaml", "z\n"), ("repo/lib/a/analysis_options.yaml", "a\n"), ("repo/lib/.hidden/analysis_options.yaml", "hidden\n")], vec![],
            Expected::Chains(vec![vec![("repo/analysis_options.yaml", "root\n")], vec![("repo/lib/a/analysis_options.yaml", "a\n")], vec![("repo/lib/z/analysis_options.yaml", "z\n")]])),
        ("relative include first", Folder, vec![("repo/lib/analysis_options.yaml", "include: base.yaml\n"), ("repo/lib/base.yaml", "base\n")], vec![],
            Expected::Chains(vec![vec![("repo/lib/base.yaml", "base\n"), ("repo/lib/analysis_options.yaml", "include: base.yaml\n")]])),
        ("include cycle", Folder, vec![("repo/lib/analysis_options.yaml", "include: base.yaml\n"), ("repo/lib/base.yaml", "include: analysis_options.yaml\n")], vec![],
            Expected::Chains(vec![vec![("repo/lib/base.yaml", "include: analysis_options.yaml\n"), ("repo/lib/analysis_options.yaml", "include: base.yaml\n")]])),
        ("linked folder walked once", Folder, vec![("repo/lib/real/analysis_options.yaml", "linked\n")], vec![("repo/lib/alias", "real")],
            Expected::Chains(vec![vec![("repo/lib/alias/analysis_options.yaml", "linked\n")]])),
        ("outside top", Folder, vec![("repo/analysis_options.yaml", "include: ../shared.yaml\n"), ("shared.yaml", "outside\n")], vec![], Expected::Failed("shared.yaml")),
        ("declared package outside top", Folder, vec![
            ("repo/lib/analysis_options.yaml", "include: package:lints/base.yaml\n"),
            ("repo/.dart_tool/package_config.json", r#"{"packages":[{"name":"lints","rootUri":"../../shared/lints","packageUri":"lib/"}]}"#),
            ("shared/lints/lib/base.yaml", "base\n"),
        ], vec![], Expected::Chains(vec![vec![
            (if cfg!(windows) { "shared/lints/lib/base.yaml" } else { "repo/.dart_tool/../../shared/lints/lib/base.yaml" }, "base\n"),
            ("repo/lib/analysis_options.yaml", "include: package:lints/base.yaml\n"),
        ]])),
        ("missing package config", Folder, vec![("repo/lib/analysis_options.yaml", "include: package:lints/base.yaml\n")], vec![], Expected::NotAvailable(&["dart pub get"])),
        ("unreadable include", Folder, vec![("repo/lib/analysis_options.yaml", "include: missing.yaml\n")], vec![("repo/lib/missing.yaml", "absent.yaml")],
            Expected::NotAvailable(&["missing.yaml", "no such file or folder"])),
        ("unreadable folder", Unreadable, vec![], vec![], Expected::Unlisted),
    ];
    let mut failed = Vec::new();
    for (name, lib, entries, links, expected) in cases {
        let result = std::panic::catch_unwind(|| {
            let base = Path::new(FAKE_TOP);
            let top = base.join("repo");
            let files = FakeFiles::new().with_folder(&top);
            let mut files = match lib {
                Lib::Folder => files.with_folder(top.join("lib")),
                Lib::Unreadable => files.with_unreadable_folder(top.join("lib")),
            };
            for (path, text) in entries { files = files.with_file(base.join(path), text); }
            for (path, target) in links { files = files.with_link(base.join(path), target); }
            let actual = options_files(&top.join("lib"), &top, &top, &files);
            match expected {
                Expected::Chains(chains) => {
                    let wanted: Vec<Vec<_>> = chains.into_iter().map(|chain| chain.into_iter()
                        .map(|(path, text)| (base.join(path), text.to_string())).collect()).collect();
                    assert_eq!(actual.unwrap(), wanted);
                }
                Expected::Failed(path) => match actual {
                    Err(Stop::Failed { stderr, .. }) => assert!(stderr.contains(path), "{stderr}"),
                    other => panic!("expected Failed naming {path}: {other:?}"),
                },
                Expected::NotAvailable(parts) => match actual {
                    Err(Stop::NotAvailable { why }) => {
                        for &part in parts { assert!(why.contains(part), "missing {part:?} in {why}"); }
                    }
                    other => panic!("expected NotAvailable naming {parts:?}: {other:?}"),
                },
                Expected::Unlisted => match actual {
                    Err(Stop::NotAvailable { why }) => {
                        assert!(why.contains("cannot list the folder"), "{why}");
                        for resolve_error in [FileError::NotFound, FileError::NotAFolder, FileError::Link] {
                            assert!(!why.ends_with(&format!(": {resolve_error}")), "resolve_dir answered, not list: {why}");
                        }
                    }
                    other => panic!("expected NotAvailable from list: {other:?}"),
                },
            }
        });
        eprintln!("{name}: {}", if result.is_ok() { "passed" } else { "FAILED" });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
