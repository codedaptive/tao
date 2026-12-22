// codechi:test zut
use super::options_files;
use crate::fake_top::FAKE_TOP;
use crate::types::Stop;
use ports_fakes::FakeFiles;
use std::path::Path;

enum Expected {
    Chains(Vec<Vec<(&'static str, &'static str)>>),
    Failed(&'static str),
    NotAvailable(&'static [&'static str]),
}

#[test]
fn options_files_cases() {
    let cases = [
        ("nearest governing file", vec![("analysis_options.yaml", "outer\n"), ("repo/analysis_options.yaml", "near\n")], vec![],
            Expected::Chains(vec![vec![("repo/analysis_options.yaml", "near\n")]])),
        ("nested path order and hidden folder", vec![("repo/analysis_options.yaml", "root\n"), ("repo/lib/z/analysis_options.yaml", "z\n"), ("repo/lib/a/analysis_options.yaml", "a\n"), ("repo/lib/.hidden/analysis_options.yaml", "hidden\n")], vec![],
            Expected::Chains(vec![vec![("repo/analysis_options.yaml", "root\n")], vec![("repo/lib/a/analysis_options.yaml", "a\n")], vec![("repo/lib/z/analysis_options.yaml", "z\n")]])),
        ("relative include first", vec![("repo/lib/analysis_options.yaml", "include: base.yaml\n"), ("repo/lib/base.yaml", "base\n")], vec![],
            Expected::Chains(vec![vec![("repo/lib/base.yaml", "base\n"), ("repo/lib/analysis_options.yaml", "include: base.yaml\n")]])),
        ("include cycle", vec![("repo/lib/analysis_options.yaml", "include: base.yaml\n"), ("repo/lib/base.yaml", "include: analysis_options.yaml\n")], vec![],
            Expected::Chains(vec![vec![("repo/lib/base.yaml", "include: analysis_options.yaml\n"), ("repo/lib/analysis_options.yaml", "include: base.yaml\n")]])),
        ("linked folder walked once", vec![("repo/lib/real/analysis_options.yaml", "linked\n")], vec![("repo/lib/alias", "real")],
            Expected::Chains(vec![vec![("repo/lib/alias/analysis_options.yaml", "linked\n")]])),
        ("outside top", vec![("repo/analysis_options.yaml", "include: ../shared.yaml\n"), ("shared.yaml", "outside\n")], vec![], Expected::Failed("shared.yaml")),
        ("declared package outside top", vec![
            ("repo/lib/analysis_options.yaml", "include: package:lints/base.yaml\n"),
            ("repo/.dart_tool/package_config.json", r#"{"packages":[{"name":"lints","rootUri":"../../shared/lints","packageUri":"lib/"}]}"#),
            ("shared/lints/lib/base.yaml", "base\n"),
        ], vec![], Expected::Chains(vec![vec![
            (if cfg!(windows) { "shared/lints/lib/base.yaml" } else { "repo/.dart_tool/../../shared/lints/lib/base.yaml" }, "base\n"),
            ("repo/lib/analysis_options.yaml", "include: package:lints/base.yaml\n"),
        ]])),
        ("missing package config", vec![("repo/lib/analysis_options.yaml", "include: package:lints/base.yaml\n")], vec![], Expected::NotAvailable(&["dart pub get"])),
        ("unreadable include", vec![("repo/lib/analysis_options.yaml", "include: missing.yaml\n")], vec![("repo/lib/missing.yaml", "absent.yaml")],
            Expected::NotAvailable(&["missing.yaml", "no such file or folder"])),
        ("missing folder", vec![], vec![], Expected::NotAvailable(&["cannot list the folder", "no such file or folder"])),
    ];
    let mut failed = Vec::new();
    for (name, entries, links, expected) in cases {
        let result = std::panic::catch_unwind(|| {
            let base = Path::new(FAKE_TOP);
            let top = base.join("repo");
            let mut files = FakeFiles::new().with_folder(&top);
            if !entries.is_empty() { files = files.with_folder(top.join("lib")); }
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
            }
        });
        eprintln!("{name}: {}", if result.is_ok() { "passed" } else { "FAILED" });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
