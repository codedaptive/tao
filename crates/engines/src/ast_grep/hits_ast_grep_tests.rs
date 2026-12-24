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
    let cases = [
        ("hard link", FakeFiles::new().with_file("w/rules/names.yml", "id: names\n").with_hard_link("w/other.yml", "w/rules/names.yml"), "names.yml", "ast-grep rule names.yml has more than one hard link: cctao reads a rule YAML only when its folder holds the only link"),
        ("fifo", FakeFiles::new().with_fifo("w/rules/names.yml"), "names.yml", "ast-grep rule names.yml is not a regular file"),
        ("unreadable folder", FakeFiles::new().with_unreadable_folder("w").with_file("w/rules/names.yml", "id: names\n"), "names.yml", "cannot read ast-grep rule names.yml: permission denied"),
        ("named folder", FakeFiles::new().with_file("w/rules/sub/names.yml", "id: names\n")
            .with_failing_call(ports_fakes::FilesOp::ReadSingleLink, 1, ports::FileError::FolderUnreadable("/w/rules/sub".into())),
            "sub/names.yml", "cannot read ast-grep rule sub/names.yml: cannot open folder /w/rules/sub"),
        ("outside link", FakeFiles::new().with_file("w/outside.yml", "id: outside\n").with_link("w/rules/names.yml", "../outside.yml"), "names.yml", "ast-grep rule names.yml is outside the rule file's folder"),
        ("file in middle", FakeFiles::new().with_file("w/rules/names.yml", "id: names\n"), "names.yml/inner.yml", "ast-grep rule names.yml/inner.yml changed while it was opened"),
        ("absolute", FakeFiles::new().with_file("w/outside.yml", "id: outside\n").with_folder("w/rules"), "/w/outside.yml", "ast-grep rule /w/outside.yml is outside the rule file's folder"),
        ("folder", FakeFiles::new().with_folder("w/rules"), ".", "ast-grep rule . is not a regular file"),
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
            base: None,
            only: &[],
        };
        let rule = Rule::new("own", Engine::AstGrep, check);
        assert_eq!(hits_ast_grep(&AST_GREP, &rule, Path::new("/w/rules"), &host),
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
        base: None,
        only: &[],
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
fn narrowing_keeps_folders_even_without_a_language_extension() {
    let files = FakeFiles::new().with_folder("w/src").with_file("w/run.py", "").with_file("w/main.rs", "");
    let mut rule = Rule::new("own", Engine::AstGrep, "names.yml");
    rule.embedded_text = Some("id: names\nlanguage: Python\n");
    let only = ["src", "main.rs", "run.py"].map(rules::RelPath::new);
    let ran = Cell::new(false);
    let host = Host {
        ports: crate::EnginePorts { files: &files, ..crate::fake_ports::fake_ports() },
        run: &|cmd| {
            assert_eq!(cmd.args[4..], ["./src", "./run.py"]);
            ran.set(true);
            Ok(ports::Output { code: Some(0), stdout: vec![], stderr: vec![] })
        },
        on_path: &|_| true,
        raw_chars: &Cell::new(None),
        skipped: &Default::default(),
        base: None,
        only: &only,
    };
    assert_eq!(hits_ast_grep(&AST_GREP, &rule, Path::new("/w"), &host), Ok(vec![]));
    assert!(ran.get());
}
