// codechi:test zut
use super::options_files;
use crate::fake_top::FAKE_TOP;
use crate::types::Stop;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use std::path::Path;

enum Lib {
    Folder,
    Unreadable,
    ResolveFailure(u64),
    OutsideFolder,
}

enum Expected {
    Chains(Vec<Vec<(&'static str, &'static str)>>),
    Failed(&'static str),
    FailedOutsideFolder,
    NotAvailable(&'static [&'static str]),
    NotAvailableFolder(&'static str),
}

#[test]
fn options_files_pubspec_failed_look() {
    let top = Path::new(FAKE_TOP).join("repo");
    let files = FakeFiles::new()
        .with_file(top.join("analysis_options.yaml"), "{}\n")
        .with_failing_call(FilesOp::ReadInfo, 3, FileError::Other("permission denied".into()));
    assert_eq!(options_files(&top, &top, &top, &files), Err(Stop::Failed {
        code: None,
        stderr: format!("{}: cctao cannot read it: permission denied; exceptions go in the rule file", top.join("pubspec.yaml").display()),
    }));
}

#[test]
fn options_files_package_config_failed_look() {
    let top = Path::new(FAKE_TOP).join("repo");
    let config = top.join(".dart_tool").join("package_config.json");
    let files = FakeFiles::new()
        .with_file(top.join("analysis_options.yaml"), "include: package:lints/base.yaml\n")
        .with_file(&config, "{}")
        .with_failing_call(FilesOp::ReadInfo, 4, FileError::Other("permission denied".into()));
    assert_eq!(options_files(&top, &top, &top, &files), Err(Stop::Failed {
        code: None,
        stderr: format!("{}: cctao cannot read it: permission denied; exceptions go in the rule file", config.display()),
    }));
}

#[test]
fn options_files_package_config_unreadable_after_good_look() {
    let top = Path::new(FAKE_TOP).join("repo");
    let files = FakeFiles::new()
        .with_file(top.join("analysis_options.yaml"), "include: package:lints/base.yaml\n")
        .with_file(top.join(".dart_tool/package_config.json"), "{}")
        .with_failing_call(FilesOp::ReadText, 2, FileError::Other("permission denied".into()));
    let why = if cfg!(windows) {
        r"C:/work\repo\.dart_tool\package_config.json: cctao cannot read it: permission denied; exceptions go in the rule file"
    } else {
        "/work/repo/.dart_tool/package_config.json: cctao cannot read it: permission denied; exceptions go in the rule file"
    };
    assert_eq!(options_files(&top, &top, &top, &files), Err(Stop::Failed { code: None, stderr: why.into() }));
}

#[test]
fn options_files_unreadable_options_fail_the_rule() {
    let top = Path::new(FAKE_TOP).join("repo");
    let denied = || FileError::Other("permission denied".into());
    let with_options = |bytes: &[u8]| FakeFiles::new().with_file(top.join("analysis_options.yaml"), bytes);
    let with_include = || with_options(b"include: base.yaml\n").with_file(top.join("base.yaml"), "{}\n");
    let options_denied = if cfg!(windows) {
        r"C:/work\repo\analysis_options.yaml: cctao cannot read it: permission denied; exceptions go in the rule file"
    } else {
        "/work/repo/analysis_options.yaml: cctao cannot read it: permission denied; exceptions go in the rule file"
    };
    let options_not_text = if cfg!(windows) {
        r"C:/work\repo\analysis_options.yaml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/work/repo/analysis_options.yaml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    let include_denied = if cfg!(windows) {
        r"C:/work\repo\base.yaml: cctao cannot read it: permission denied; exceptions go in the rule file"
    } else {
        "/work/repo/base.yaml: cctao cannot read it: permission denied; exceptions go in the rule file"
    };
    for (name, files, why) in [
        ("failed look", with_options(b"{}\n").with_failing_call(FilesOp::ReadInfo, 1, denied()), options_denied),
        ("not UTF-8", with_options(b"\xff\xfe"), options_not_text),
        ("include resolve denied", with_include().with_failing_call(FilesOp::ResolveFile, 2, denied()), include_denied),
        (
            "include folder resolve denied",
            with_options(b"include: base.yaml\n").with_folder(top.join("base.yaml"))
                .with_failing_call(FilesOp::ResolveDir, 3, denied()),
            include_denied,
        ),
        ("include read denied", with_include().with_failing_call(FilesOp::ReadText, 2, denied()), include_denied),
    ] {
        let got = options_files(&top, &top, &top, &files);
        assert_eq!(got, Err(Stop::Failed { code: None, stderr: why.into() }), "{name}");
    }
}

#[test]
fn options_files_pipe_include_is_not_a_regular_file() {
    let top = Path::new(FAKE_TOP).join("repo");
    let base_why = if cfg!(windows) {
        r"C:/work\repo\base.yaml: cctao cannot read it: not a regular file; exceptions go in the rule file"
    } else {
        "/work/repo/base.yaml: cctao cannot read it: not a regular file; exceptions go in the rule file"
    };
    let link_why = if cfg!(windows) {
        r"C:/work\repo\link.yaml: cctao cannot read it: not a regular file; exceptions go in the rule file"
    } else {
        "/work/repo/link.yaml: cctao cannot read it: not a regular file; exceptions go in the rule file"
    };
    let folder_why = if cfg!(windows) {
        r"cannot read the analysis options file C:/work\repo\base.yaml: not a regular file"
    } else {
        "cannot read the analysis options file /work/repo/base.yaml: not a regular file"
    };
    let with_options = |include| FakeFiles::new().with_folder(&top)
        .with_file(top.join("analysis_options.yaml"), include);
    let cases = [
        ("pipe include", with_options("include: base.yaml\n").with_fifo(top.join("base.yaml")),
            Stop::Failed { code: None, stderr: base_why.into() }),
        ("link to a pipe", with_options("include: link.yaml\n")
            .with_link(top.join("link.yaml"), "pipe.yaml").with_fifo(top.join("pipe.yaml")),
            Stop::Failed { code: None, stderr: link_why.into() }),
        ("folder include", with_options("include: base.yaml\n").with_folder(top.join("base.yaml")),
            Stop::NotAvailable { why: folder_why.into() }),
    ];
    let mut failed = Vec::new();
    for (name, files, expected) in cases {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            assert_eq!(options_files(&top, &top, &top, &files), Err(expected));
        }));
        eprintln!("{name}: {}", if result.is_ok() { "passed" } else { "FAILED" });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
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
        ("nearest package root", Folder, vec![
            ("repo/lib/pubspec.yaml", "name: child\n"),
            ("repo/lib/analysis_options.yaml", "include: package:lints/base.yaml\n"),
            ("repo/lib/.dart_tool/package_config.json", r#"{"packages":[{"name":"lints","rootUri":"lints"}]}"#),
            ("repo/lib/.dart_tool/lints/lib/base.yaml", "child\n"),
        ], vec![], Expected::Chains(vec![vec![
            ("repo/lib/.dart_tool/lints/lib/base.yaml", "child\n"),
            ("repo/lib/analysis_options.yaml", "include: package:lints/base.yaml\n"),
        ]])),
        ("invalid include", Folder, vec![("repo/lib/analysis_options.yaml", "include: 'open\n")], vec![],
            Expected::Failed("analysis_options.yaml: line 1:")),
        ("unknown package", Folder, vec![
            ("repo/lib/analysis_options.yaml", "include: package:lints/base.yaml\n"),
            ("repo/.dart_tool/package_config.json", r#"{"packages":[]}"#),
        ], vec![], Expected::NotAvailable(&["package:lints/base.yaml", "package_config.json does not resolve", "dart pub get"])),
        ("missing package config", Folder, vec![("repo/lib/analysis_options.yaml", "include: package:lints/base.yaml\n")], vec![], Expected::NotAvailable(&["dart pub get"])),
        ("unreadable include", Folder, vec![("repo/lib/analysis_options.yaml", "include: missing.yaml\n")], vec![("repo/lib/missing.yaml", "absent.yaml")],
            Expected::NotAvailable(&["missing.yaml", "no such file or folder"])),
        ("missing include", Folder, vec![("repo/lib/analysis_options.yaml", "include: missing.yaml\n")], vec![],
            Expected::NotAvailable(&["cannot read the analysis options file ", "missing.yaml: no such file or folder"])),
        ("unreadable folder", Unreadable, vec![], vec![],
            Expected::Failed("analysis_options.yaml: cctao cannot read it: permission denied; exceptions go in the rule file")),
        ("resolve top folder fails", Lib::ResolveFailure(1), vec![], vec![],
            Expected::NotAvailableFolder("lib")),
        ("resolve nested folder fails", Lib::ResolveFailure(2), vec![("repo/lib/sub/file", "")], vec![],
            Expected::NotAvailableFolder("lib/sub")),
        ("folder include outside top", Lib::OutsideFolder, vec![("repo/lib/analysis_options.yaml", "include: ../../shared\n")], vec![], Expected::FailedOutsideFolder),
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
                Lib::ResolveFailure(n) => files.with_folder(top.join("lib"))
                    .with_failing_call(FilesOp::ResolveDir, n, FileError::Other("resolve failed".into())),
                Lib::OutsideFolder => files.with_folder(top.join("lib")).with_folder(base.join("shared")),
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
                Expected::FailedOutsideFolder => match actual {
                    Err(Stop::Failed { stderr, .. }) => {
                        let read_as = if cfg!(windows) { r" (read as C:\work\shared)" } else { " (read as /work/shared)" };
                        assert!(stderr.contains(read_as), "{stderr}");
                        assert!(stderr.contains("outside the repository top"), "{stderr}");
                    }
                    other => panic!("expected Failed for outside folder: {other:?}"),
                },
                Expected::NotAvailableFolder(folder) => match actual {
                    Err(Stop::NotAvailable { why }) => {
                        let expected = folder.split('/').fold(top.clone(), |path, component| path.join(component));
                        assert!(why.contains("cannot list the folder"), "{why}");
                        assert!(why.contains(&format!("{} for its", expected.display())), "{why}");
                        assert!(why.contains("resolve failed"), "{why}");
                    }
                    other => panic!("expected NotAvailable for folder: {other:?}"),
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

#[test]
fn options_files_nested_include_unreadable() {
    let top = Path::new(FAKE_TOP).join("repo");
    let files = FakeFiles::new()
        .with_file(top.join("analysis_options.yaml"), "include: sub/deeper/inc.yaml\n")
        .with_file(top.join("sub/deeper/inc.yaml"), b"\xff\xfe");
    let expected = if cfg!(windows) {
        r"C:/work\repo\sub\deeper\inc.yaml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/work/repo/sub/deeper/inc.yaml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(options_files(&top, &top, &top, &files), Err(Stop::Failed { code: None, stderr: expected.into() }));
}
