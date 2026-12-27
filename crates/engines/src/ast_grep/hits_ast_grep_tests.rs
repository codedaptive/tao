// codechi:test zut
use super::{hits_ast_grep, AST_GREP};
use crate::host::Host;
use crate::types::Stop;
use ports_fakes::FakeFiles;
use rules::{Engine, Rule, RuleFile};
use std::cell::Cell;
use std::path::Path;

#[test]
fn repository_yaml_open_errors() {
    let folder = Path::new("/w/rules");
    let unreadable = format!("cannot read {}: cannot open folder /w; cctao does not run ast-grep there",
        folder.join("sgconfig.yml").display());
    let cases = [
        ("hard link", FakeFiles::new().with_file("w/rules/names.yml", "id: names\n").with_hard_link("w/other.yml", "w/rules/names.yml"), "names.yml", "ast-grep rule names.yml has more than one hard link: cctao reads a rule YAML only when its folder holds the only link (override: ast_grep_rule_hard_linked)"),
        ("fifo", FakeFiles::new().with_fifo("w/rules/names.yml"), "names.yml", "ast-grep rule names.yml is not a regular file"),
        ("unreadable folder", FakeFiles::new().with_unreadable_folder("w").with_file("w/rules/names.yml", "id: names\n"), "names.yml", unreadable.as_str()),
        ("named folder", FakeFiles::new().with_file("w/rules/sub/names.yml", "id: names\n")
            .with_failing_call(ports_fakes::FilesOp::ReadSingleLink, 1, ports::FileError::FolderUnreadable("/w/rules/sub".into())),
            "sub/names.yml", "cannot read ast-grep rule sub/names.yml: cannot open folder /w/rules/sub"),
        ("link", FakeFiles::new().with_file("w/outside.yml", "id: outside\n").with_link("w/rules/names.yml", "../outside.yml"), "names.yml", "ast-grep rule names.yml meets a link: cctao opens a rule YAML without following links (override: ast_grep_rule_through_links)"),
        ("file in middle", FakeFiles::new().with_file("w/rules/names.yml", "id: names\n"), "names.yml/inner.yml", "ast-grep rule names.yml/inner.yml changed while it was opened"),
        ("absolute", FakeFiles::new().with_file("w/outside.yml", "id: outside\n").with_folder("w/rules"), "/w/outside.yml", "ast-grep rule /w/outside.yml is outside the rule file's folder (override: ast_grep_rule_outside_folder)"),
        ("folder", FakeFiles::new().with_folder("w/rules"), ".", "ast-grep rule . is not a regular file"),
        ("folder marked", FakeFiles::new().with_file("w/rules/names.yml", "id: names\n"), "names.yml/", "ast-grep rule names.yml/ is not a regular file"),
        ("invalid utf8", FakeFiles::new().with_file("w/rules/names.yml", [0xff]), "names.yml", "cannot read ast-grep rule names.yml: not UTF-8 text"),
        ("missing", FakeFiles::new().with_folder("w/rules"), "missing.yml", "cannot read ast-grep rule missing.yml: no such file or folder"),
    ];
    for (label, fake, check, expected) in cases {
        let host = Host {
            ports: crate::EnginePorts { files: &fake, ..crate::fake_ports::fake_ports() },
            run: &|_| panic!("unexpected run"),
            on_path: &|_| panic!("unexpected lookup"),
            raw_chars: &Cell::new(None),
            skipped: &Default::default(),
            uncertain: &Default::default(),
            base: None,
            only: &[], settings: &[],
        };
        let rule = Rule::new("own", Engine::AstGrep, check);
        assert_eq!(hits_ast_grep(&AST_GREP, &rule, folder, &host),
            Err(Stop::Failed { code: None, stderr: expected.into() }), "{label}");
    }
}

#[test]
fn embedded_mode_errors_precede_io() {
    let folder = Path::new(".");
    let host = Host {
        ports: crate::fake_ports::fake_ports(),
        run: &|_| panic!("unexpected run"),
        on_path: &|_| panic!("unexpected lookup"),
        raw_chars: &Cell::new(None),
        skipped: &Default::default(),
        uncertain: &Default::default(),
        base: None,
        only: &[], settings: &[],
    };
    let text = "version = 1\n[[rule]]\nid = 'a'\nengine = 'ast-grep'\ncheck = 'r.yml'\nfix = 'f'";
    for (params, why) in [
        ("resolve = 3", "param resolve in r.yml: not a string naming Ting's config"),
        ("resolve = 'cfg'", "unknown param {{resolve}} in r.yml"),
        ("count = 'lines'", "param count in r.yml: takes only \"setup-vs-tests\""),
    ] {
        let mut file = RuleFile::parse(&format!("{text}\nparams = {{ {params} }}"), folder).unwrap();
        file.rules[0].embedded_text = Some("id: {{resolve}}");
        assert_eq!(hits_ast_grep(&AST_GREP, &file.rules[0], folder, &host),
            Err(Stop::Failed { code: None, stderr: why.into() }), "{params}");
    }
}

#[test]
fn narrowing_lists_only_the_named_files_of_the_rule_language() {
    let folder = Path::new(crate::fake_top::FAKE_TOP);
    let listed = ["src/a.py", "main.rs", "run.py", "lib/b.py"];
    let files = listed.iter().fold(FakeFiles::new(), |files, path| files.with_file(folder.join(path), ""))
        .with_file(folder.join("names.yml"), "id: names\nlanguage: Python\n")
        .with_hard_link(folder.join("other.yml"), folder.join("names.yml"));
    let repo = crate::fake_copy::fake_copy(&listed);
    let mut rule = Rule::new("own", Engine::AstGrep, "names.yml");
    rule.embedded_text = Some("id: names\nlanguage: Python\n");
    let only = ["src", "main.rs", "run.py"].map(rules::RelPath::new);
    let ran = Cell::new(false);
    let host = Host {
        ports: crate::EnginePorts { files: &files, repo: &repo, ..crate::fake_ports::fake_ports() },
        run: &|cmd| {
            assert_eq!(cmd.args[..3], ["scan", "--custom-languages", "ignore"]);
            assert_eq!(cmd.args[8..], ["./src/a.py", "./run.py"]);
            ran.set(true);
            Ok(ports::Output { code: Some(0), stdout: vec![], stderr: vec![] })
        },
        on_path: &|_| true,
        raw_chars: &Cell::new(None),
        skipped: &Default::default(),
        uncertain: &Default::default(),
        base: None,
        only: &only, settings: &[],
    };
    assert_eq!(hits_ast_grep(&AST_GREP, &rule, folder, &host), Ok(vec![]));
    assert!(ran.get());

    let host = Host { settings: &[rules::RuleSetting::AstGrepRuleHardLinked], ..host };
    rule.embedded_text = None;
    ran.set(false);
    assert_eq!(hits_ast_grep(&AST_GREP, &rule, folder, &host), Ok(vec![]));
    assert!(ran.get());
}

#[test]
fn sgconfig_refusals_precede_rule_reads_and_spawns() {
    let declared = "customLanguages: {}\n";
    let why = "declares customLanguages, which can load native code; cctao does not run ast-grep there";
    let root = Path::new(if cfg!(windows) { r"C:\" } else { "/" });
    let w = root.join("w");
    let rules = w.join("rules");
    let yml = rules.join("sgconfig.yml").display().to_string();
    let cases = [
        ("yml", FakeFiles::new().with_file("w/rules/sgconfig.yml", declared), &rules, "", format!("{yml} {why}")),
        ("yaml", FakeFiles::new().with_file("w/rules/sgconfig.yaml", declared), &rules, "", format!("{} {why}", rules.join("sgconfig.yaml").display())),
        ("above repository", FakeFiles::new().with_file("sgconfig.yml", declared).with_folder("w/repo/rules"), &w.join("repo").join("rules"), "", format!("{} {why}", root.join("sgconfig.yml").display())),
        ("yml before yaml", FakeFiles::new().with_file("w/rules/sgconfig.yml", declared).with_file("w/rules/sgconfig.yaml", "ruleDirs: []\n"), &rules, "", format!("{yml} {why}")),
        ("second document", FakeFiles::new().with_file("w/rules/sgconfig.yml", "a: 1\n---\nb: 2\n"), &rules, "", format!("cannot read {yml}: line 2: a second YAML document; cctao does not run ast-grep there")),
        ("non UTF-8", FakeFiles::new().with_file("w/rules/sgconfig.yml", [0xff]), &rules, "", format!("cannot read {yml}: not UTF-8 text; cctao does not run ast-grep there")),
        ("symlink", FakeFiles::new().with_file("w/rules/target.yml", declared).with_link("w/rules/sgconfig.yml", "target.yml"), &rules, "", format!("cannot read {yml}: a link, not followed; cctao does not run ast-grep there")),
        ("resolve", FakeFiles::new().with_file("w/rules/sgconfig.yml", declared), &rules, "resolve", format!("{yml} {why}")),
        ("count", FakeFiles::new().with_file("w/rules/sgconfig.yml", declared), &rules, "count", format!("{yml} {why}")),
        ("missing rule YAML", FakeFiles::new().with_file("w/rules/sgconfig.yml", declared), &rules, "missing", format!("{yml} {why}")),
    ];
    let mut failed = Vec::new();
    for (label, files, folder, mode, expected) in cases {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let files = if mode == "missing" { files } else { files.with_file(folder.join("names.yml"), "id: names\nlanguage: Python\n") };
            let params = match mode {
                "resolve" => "params = { resolve = 'ting.json' }\n",
                "count" => "params = { count = 'setup-vs-tests' }\n",
                _ => "",
            };
            let text = format!("version = 1\n[[rule]]\nid = 'own'\nengine = 'ast-grep'\ncheck = 'names.yml'\nfix = 'f'\n{params}");
            let mut file = RuleFile::parse(&text, folder).unwrap();
            if mode == "resolve" { file.rules[0].embedded_text = Some("id: {{resolve}}\n"); }
            if mode == "count" { file.rules[0].embedded_text = Some("id: names\nlanguage: Python\n"); }
            let host = Host {
                ports: crate::EnginePorts { files: &files, ..crate::fake_ports::fake_ports() },
                run: &|_| panic!("unexpected run: {label}"),
                on_path: &|_| panic!("unexpected lookup: {label}"),
                raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: Some("abc123"), only: &[], settings: &[],
            };
            assert_eq!(hits_ast_grep(&AST_GREP, &file.rules[0], folder, &host),
                Err(Stop::Failed { code: None, stderr: expected }), "{label}");
        }));
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn resolve_scan_passes_custom_languages_ignore() {
    let folder = Path::new(crate::fake_top::FAKE_TOP);
    let files = FakeFiles::new()
        .with_file(folder.join("ting.json"), r#"{"resolve":[{"language":"python","call":"host.<name>","to":["a/<name>.py"]}]}"#)
        .with_file(folder.join("a/foo.py"), "def foo(): pass\n");
    let repo = crate::fake_copy::fake_copy(&["a/foo.py"]);
    let text = "version = 1\n[[rule]]\nid = 'own'\nengine = 'ast-grep'\ncheck = 'names.yml'\nfix = 'f'\nparams = { resolve = 'ting.json' }\n";
    let mut file = RuleFile::parse(text, folder).unwrap();
    file.rules[0].embedded_text = Some("id: names\nlanguage: Python\n");
    let ran = Cell::new(false);
    let host = Host {
        ports: crate::EnginePorts { files: &files, repo: &repo, ..crate::fake_ports::fake_ports() },
        run: &|cmd| {
            assert_eq!(cmd.args[..3], ["scan", "--custom-languages", "ignore"]);
            ran.set(true);
            Ok(ports::Output { code: Some(0), stdout: vec![], stderr: vec![] })
        },
        on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let got = hits_ast_grep(&AST_GREP, &file.rules[0], folder, &host).unwrap();
    assert!(ran.get());
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].path, rules::RelPath::new("a/foo.py"));
    assert_eq!(got[0].what, "resolve entry 1 (host.<name>) declares foo here, but the file defines no module-level function");
}

#[test]
fn clean_nearest_sgconfig_allows_scan() {
    let top = Path::new(crate::fake_top::FAKE_TOP);
    let folder = top.join("rules");
    let repo = crate::fake_copy::fake_copy(&["rules/run.py"]);
    let clean = || FakeFiles::new().with_file(folder.join("run.py"), "").with_file(folder.join("sgconfig.yml"), "ruleDirs: []\n");
    let cases = [
        ("yml shadows yaml", clean().with_file(folder.join("sgconfig.yaml"), "customLanguages: {}\n")),
        ("nearer shadows ancestor", clean().with_file(top.join("sgconfig.yml"), "customLanguages: {}\n")),
    ];
    let mut failed = Vec::new();
    for (label, files) in cases {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut rule = Rule::new("own", Engine::AstGrep, "names.yml");
            rule.embedded_text = Some("id: names\nlanguage: Python\n");
            let ran = Cell::new(false);
            let host = Host {
                ports: crate::EnginePorts { files: &files, repo: &repo, ..crate::fake_ports::fake_ports() },
                run: &|cmd| {
                    assert_eq!(cmd.args[..3], ["scan", "--custom-languages", "ignore"], "{label}");
                    ran.set(true);
                    Ok(ports::Output { code: Some(0), stdout: vec![], stderr: vec![] })
                },
                on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
            };
            assert_eq!(hits_ast_grep(&AST_GREP, &rule, &folder, &host), Ok(vec![]), "{label}");
            assert!(ran.get(), "{label}");
        }));
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn hits_ast_grep_keeps_scan_batch_order() {
    let case = "two 17,000-character Python names exceed 32,767";
    let names = [format!("{}.py", "z".repeat(17_000)), format!("{}.py", "a".repeat(17_000))];
    let only = names.each_ref().map(|name| rules::RelPath::new(name));
    let folder = Path::new(crate::fake_top::FAKE_TOP);
    let files = names.iter().fold(FakeFiles::new(), |files, name| files.with_file(folder.join(name), ""));
    let repo = crate::fake_copy::fake_copy(&names.each_ref().map(String::as_str));
    let mut rule = Rule::new("own", Engine::AstGrep, "names.yml");
    rule.embedded_text = Some("id: names\nlanguage: Python\n");
    let seen = std::cell::RefCell::new(Vec::new());
    let host = Host {
        ports: crate::EnginePorts { files: &files, repo: &repo, ..crate::fake_ports::fake_ports() },
        run: &|cmd| {
            let index = seen.borrow().len();
            seen.borrow_mut().push(cmd.args[8..].to_vec());
            let report = serde_json::json!({"file": names[index], "message": (["first", "second"][index]),
                "range": {"start": {"line": 2, "column": 0}}});
            Ok(ports::Output { code: Some(0), stdout: report.to_string().into_bytes(), stderr: vec![] })
        },
        on_path: &|_| false, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &only, settings: &[],
    };
    let hits = hits_ast_grep(&AST_GREP, &rule, folder, &host).unwrap();
    assert_eq!(seen.into_inner(), names.map(|name| vec![std::ffi::OsString::from(format!("./{name}"))]), "{case}");
    assert_eq!(hits, vec![
        crate::Hit { path: only[0].clone(), line: Some(3), col: Some(1), what: "first".into() },
        crate::Hit { path: only[1].clone(), line: Some(3), col: Some(1), what: "second".into() },
    ], "{case}");
}
