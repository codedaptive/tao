// codechi:test zit
#[path = "support/disk_ports.rs"]
mod disk_ports;
#[path = "support/git.rs"]
mod git;
use std::fs;

use engines::{availability_in, ast_grep::{fill_params, parse_ast_grep, AST_GREP}, entry_cmd, run_rules_versioned_at, Availability, TempFile};
use rules::{Engine, RelPath, RuleFile, RuleOutcome, NO_FILE_UNDER_PATHS_WHY};

#[path = "support/read_rule_file.rs"]
mod read_rule_file;

#[test]
fn ast_grep_runs_a_list_parameterized_rule_and_removes_the_temp_file() {
    let folder = std::env::temp_dir().join(format!("engines-zit-{}-ast-grep", std::process::id()));
    fs::create_dir(&folder).unwrap();
    let folder = fs::canonicalize(folder).unwrap();
    assert_eq!(availability_in(Engine::AstGrep, &folder, disk_ports::disk_ports()), Availability::Available);
    fs::write(folder.join("example.js"), "console.log(foo);\nconsole.log(baz);\n").unwrap();
    let yaml = "id: selected-names\nlanguage: JavaScript\nmessage: matched name\nseverity: warning\nrule:\n  kind: identifier\n  regex: '^(?:{{names}})$'\n";
    let rule = fill_params(yaml, &serde_json::json!({"names": ["foo", "bar"]})).unwrap();
    let temp = TempFile::write(&host::Disk, "ast-grep", "yml", &rule).unwrap();
    let rule_path = temp.path.clone();
    let result = procio::run(
        &entry_cmd(&AST_GREP, temp.path.as_os_str(), &[], None, &folder, disk_ports::disk_ports()),
        &host::SystemClock::default(),
    )
    .map(|out| parse_ast_grep(&out, &folder, &folder));
    drop(temp);
    let rule_removed = !rule_path.exists();
    fs::remove_dir_all(&folder).unwrap();
    assert!(rule_removed, "temporary rule remains at {}", rule_path.display());
    let hits = result.unwrap().unwrap();
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert_eq!(hits[0].path, RelPath::new("example.js"));
    assert_eq!(hits[0].line, Some(1));
    assert_eq!(hits[0].col, Some(13));
    assert!(hits[0].what.contains("matched name"), "{:?}", hits[0]);
}

#[test]
fn ast_grep_reports_a_file_an_ignore_file_lists() {
    let folder = std::env::temp_dir().join(format!("engines-zit-{}-ast-grep-ignore", std::process::id()));
    fs::create_dir(&folder).unwrap();
    let folder = fs::canonicalize(folder).unwrap();
    assert_eq!(availability_in(Engine::AstGrep, &folder, disk_ports::disk_ports()), Availability::Available);
    fs::write(folder.join("example.js"), "console.log(foo);\n").unwrap();
    fs::write(folder.join(".ignore"), "example.js\n").unwrap();
    let yaml = "id: selected-names\nlanguage: JavaScript\nmessage: matched name\nseverity: warning\nrule:\n  kind: identifier\n  regex: '^(?:{{names}})$'\n";
    let rule = fill_params(yaml, &serde_json::json!({"names": ["foo"]})).unwrap();
    let temp = TempFile::write(&host::Disk, "ast-grep", "yml", &rule).unwrap();
    let result = procio::run(
        &entry_cmd(&AST_GREP, temp.path.as_os_str(), &[], None, &folder, disk_ports::disk_ports()),
        &host::SystemClock::default(),
    )
    .map(|out| parse_ast_grep(&out, &folder, &folder));
    drop(temp);
    fs::remove_dir_all(&folder).unwrap();
    let hits = result.unwrap().unwrap();
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert_eq!(hits[0].path, RelPath::new("example.js"));
    assert_eq!(hits[0].line, Some(1));
    assert_eq!(hits[0].col, Some(13));
}

#[test]
fn ast_grep_scans_a_tracked_gitignored_file_named_on_its_command_line() {
    let folder = std::env::temp_dir().join(format!("engines-zit-{}-ast-grep-gitignored", std::process::id()));
    fs::create_dir(&folder).unwrap();
    let folder = fs::canonicalize(folder).unwrap();
    assert_eq!(availability_in(Engine::AstGrep, &folder, disk_ports::disk_ports()), Availability::Available);
    git::git(&folder, &["init", "-q"], b"");
    fs::write(folder.join(".gitignore"), "build/\n").unwrap();
    fs::create_dir(folder.join("build")).unwrap();
    fs::write(folder.join("build/a.js"), "console.log(foo);\n").unwrap();
    git::git(&folder, &["add", "-f", "build/a.js", ".gitignore"], b"");
    git::git(&folder, &["-c", "user.name=Test", "-c", "user.email=test@example.com", "commit", "-qm", "fixture"], b"");
    let yaml = "id: selected-names\nlanguage: JavaScript\nmessage: matched name\nseverity: warning\nrule:\n  kind: identifier\n  regex: '^(?:{{names}})$'\n";
    let rule = fill_params(yaml, &serde_json::json!({"names": ["foo"]})).unwrap();
    let temp = TempFile::write(&host::Disk, "ast-grep", "yml", &rule).unwrap();
    let mut cmd = entry_cmd(&AST_GREP, temp.path.as_os_str(), &[], None, &folder, disk_ports::disk_ports());
    cmd.args.push("./build/a.js".into());
    let result = procio::run(&cmd, &host::SystemClock::default())
        .map(|out| parse_ast_grep(&out, &folder, &folder));
    drop(temp);
    fs::remove_dir_all(&folder).unwrap();
    let hits = result.unwrap().unwrap();
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert_eq!(hits[0].path, RelPath::new("build/a.js"));
    assert_eq!(hits[0].line, Some(1));
    assert_eq!(hits[0].col, Some(13));
}

fn tracked_gitignored_finding(tag: &str, only: &[RelPath]) {
    let folder = std::env::temp_dir().join(format!("engines-zit-{}-ast-grep-{tag}", std::process::id()));
    fs::create_dir(&folder).unwrap();
    let folder = fs::canonicalize(folder).unwrap();
    git::git(&folder, &["init", "-q"], b"");
    fs::write(folder.join(".gitignore"), "a.js\n").unwrap();
    fs::create_dir(folder.join("build")).unwrap();
    fs::write(folder.join("build/a.js"), "console.log(foo);\n").unwrap();
    git::git(&folder, &["add", "-f", "build/a.js", ".gitignore"], b"");
    git::git(&folder, &["-c", "user.name=Test", "-c", "user.email=test@example.com", "commit", "-qm", "fixture"], b"");
    fs::write(folder.join("notes.txt"), "notes\n").unwrap();
    fs::write(folder.join("names.yml"), "id: names\nlanguage: JavaScript\nmessage: matched name\nseverity: warning\nrule:\n  kind: identifier\n  regex: '^foo$'\n").unwrap();
    let file = RuleFile::parse("version = 1\n[[rule]]\nid = 'names'\nengine = 'ast-grep'\ncheck = 'names.yml'\nfix = 'f'\n", &folder).unwrap();
    let outcomes: Vec<_> = run_rules_versioned_at(&file, &folder, only, None, disk_ports::disk_ports())
        .runs.into_iter().map(|run| run.outcome).collect();
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(outcomes.len(), 1, "{outcomes:?}");
    let RuleOutcome::Findings(findings) = &outcomes[0] else { panic!("expected finding: {outcomes:?}") };
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].path, RelPath::new("build/a.js"));
    assert_eq!(findings[0].line(), Some(1));
    assert_eq!(findings[0].col, Some(13));
}

#[test]
fn ast_grep_whole_run_scans_a_tracked_gitignored_file() {
    tracked_gitignored_finding("gitignored-whole", &[]);
}

#[test]
fn ast_grep_folder_run_scans_a_tracked_gitignored_file() {
    tracked_gitignored_finding("gitignored-folder", &[RelPath::new("build")]);
}

#[test]
fn a_narrowed_own_ast_grep_rule_with_no_file_of_its_language_is_not_applicable() {
    let folder = std::env::temp_dir().join(format!("engines-zit-{}-ast-grep-narrowed-no-language", std::process::id()));
    fs::create_dir(&folder).unwrap();
    let folder = fs::canonicalize(folder).unwrap();
    git::git(&folder, &["init", "-q"], b"");
    fs::create_dir(folder.join("src")).unwrap();
    fs::write(folder.join("src/b.py"), "foo = 1\n").unwrap();
    fs::create_dir(folder.join("src/.h")).unwrap();
    fs::write(folder.join("src/.h/a.js"), "console.log(foo);\n").unwrap();
    fs::write(folder.join("names.yml"), "id: names\nlanguage: JavaScript\nmessage: matched name\nseverity: warning\nrule:\n  kind: identifier\n  regex: '^foo$'\n").unwrap();
    let file = RuleFile::parse("version = 1\n[[rule]]\nid = 'names'\nengine = 'ast-grep'\ncheck = 'names.yml'\nfix = 'f'\n", &folder).unwrap();
    let runs = run_rules_versioned_at(&file, &folder, &[RelPath::new("src")], None, disk_ports::disk_ports()).runs;
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(runs.len(), 1, "{runs:?}");
    assert_eq!(runs[0].outcome, RuleOutcome::Findings(vec![]));
    assert_eq!(runs[0].no_files.as_deref(), Some(NO_FILE_UNDER_PATHS_WHY));
}

#[test]
fn run_rules_rejects_ast_grep_yaml_outside_the_rule_folder() {
    let root = std::env::temp_dir().join(format!("engines-zit-{}-ast-grep-outside", std::process::id()));
    fs::create_dir(&root).unwrap();
    let root = fs::canonicalize(root).unwrap();
    let folder = root.join("rules");
    fs::create_dir(&folder).unwrap();
    fs::write(root.join("outside.yml"), "id: names\nlanguage: JavaScript\nmessage: matched name\nseverity: warning\nrule:\n  kind: identifier\n").unwrap();
    fs::write(folder.join("tao.toml"), "version = 1\n[[rule]]\nid = \"outside\"\nengine = \"ast-grep\"\ncheck = \"../outside.yml\"\nfix = \"f\"\n").unwrap();
    let file = read_rule_file::read_rule_file(&folder.join("tao.toml")).unwrap();
    let outcomes = run_rules_versioned_at(&file, &root, &[], None, disk_ports::disk_ports()).runs.into_iter().map(|run| (run.rule, run.outcome)).collect::<Vec<_>>();
    fs::remove_dir_all(&root).unwrap();
    assert_eq!(outcomes, vec![("outside".to_string(), RuleOutcome::Failed {
        rule: "outside".to_string(),
        engine: Engine::AstGrep,
        code: None,
        stderr: "ast-grep rule ../outside.yml is outside the rule file's folder".to_string(),
        errors: Vec::new(),
    })]);
}

const EMBEDDED_YAML: &str = "id: selected-names\nlanguage: JavaScript\nmessage: embedded matched name\nseverity: warning\nrule:\n  kind: identifier\n  regex: '^(?:{{names}})$'\n";
const BROKEN_YAML: &str = "id: broken\nlanguage: NotALanguage\nrule:\n  kind: identifier\n";
const REPOSITORY_YAML: &str = "id: repository-names\nlanguage: JavaScript\nmessage: repository matched name\nseverity: warning\nrule:\n  kind: identifier\n  regex: '^(?:{{names}})-never$'\n";
const EMBEDDED_RULE: &str = "version = 1\n[[rule]]\nid = \"embedded\"\nengine = \"ast-grep\"\ncheck = \"baseline.yml\"\nfix = \"Rename the identifier.\"\nparams = { names = [\"foo\"] }\n";
const UNPARAMETERIZED_RULE: &str = "version = 1\n[[rule]]\nid = \"embedded\"\nengine = \"ast-grep\"\ncheck = \"baseline.yml\"\nfix = \"Rename the identifier.\"\n";

fn embedded_outcomes(tag: &str, rule: &str, yaml: &'static str, repository_yaml: Option<&str>) -> Vec<RuleOutcome> {
    let folder = std::env::temp_dir().join(format!("engines-zit-{}-{tag}", std::process::id()));
    fs::create_dir(&folder).unwrap();
    let folder = fs::canonicalize(folder).unwrap();
    assert_eq!(availability_in(Engine::AstGrep, &folder, disk_ports::disk_ports()), Availability::Available);
    git::git(&folder, &["init", "-q"], b"");
    fs::write(folder.join("example.js"), "console.log(foo);\n").unwrap();
    if let Some(text) = repository_yaml {
        fs::write(folder.join("baseline.yml"), text).unwrap();
    }
    let mut file = RuleFile::parse(rule, &folder).unwrap();
    file.rules[0].embedded_text = Some(yaml);
    let outcomes = run_rules_versioned_at(&file, &folder, &[], None, disk_ports::disk_ports()).runs.into_iter().map(|run| run.outcome).collect();
    fs::remove_dir_all(&folder).unwrap();
    outcomes
}

fn assert_embedded_finding(outcomes: Vec<RuleOutcome>) {
    assert_eq!(outcomes.len(), 1, "{outcomes:?}");
    let RuleOutcome::Findings(findings) = &outcomes[0] else {
        panic!("expected findings, got {:?}", outcomes[0]);
    };
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].path, RelPath::new("example.js"));
    assert_eq!(findings[0].line(), Some(1));
    assert_eq!(findings[0].what, "embedded matched name");
}

#[test]
fn embedded_ast_grep_finds_violation_with_filled_params_and_no_repository_yaml() {
    assert_embedded_finding(embedded_outcomes("embedded-params", EMBEDDED_RULE, EMBEDDED_YAML, None));
}

#[test]
fn embedded_ast_grep_yaml_takes_precedence_over_repository_yaml() {
    assert_embedded_finding(embedded_outcomes("embedded-precedence", EMBEDDED_RULE, EMBEDDED_YAML, Some(REPOSITORY_YAML)));
}

#[test]
fn clean_sgconfig_allows_ast_grep_finding() {
    let folder = std::env::temp_dir().join(format!("engines-zit-{}-sgconfig-clean", std::process::id()));
    fs::create_dir(&folder).unwrap();
    let folder = fs::canonicalize(folder).unwrap();
    git::git(&folder, &["init", "-q"], b"");
    fs::write(folder.join("sgconfig.yml"), "ruleDirs: []\n").unwrap();
    fs::write(folder.join("example.js"), "console.log(foo);\n").unwrap();
    fs::write(folder.join("names.yml"), "id: names\nlanguage: JavaScript\nmessage: matched name\nseverity: warning\nrule:\n  kind: identifier\n  regex: '^foo$'\n").unwrap();
    fs::write(folder.join("tao.toml"), "version = 1\n[[rule]]\nid = 'names'\nengine = 'ast-grep'\ncheck = 'names.yml'\nfix = 'f'\n").unwrap();
    let file = read_rule_file::read_rule_file(&folder.join("tao.toml")).unwrap();
    let outcomes: Vec<_> = run_rules_versioned_at(&file, &folder, &[], None, disk_ports::disk_ports()).runs.into_iter().map(|run| run.outcome).collect();
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(outcomes.len(), 1);
    let RuleOutcome::Findings(findings) = &outcomes[0] else { panic!("expected finding: {outcomes:?}") };
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].path, RelPath::new("example.js"));
    assert_eq!(findings[0].line(), Some(1));
    assert_eq!(findings[0].what, "matched name");
}

#[test]
fn custom_languages_refuses_all_rules_with_the_same_reason() {
    let folder = std::env::temp_dir().join(format!("engines-zit-{}-sgconfig-native", std::process::id()));
    fs::create_dir(&folder).unwrap();
    let folder = fs::canonicalize(folder).unwrap();
    fs::write(folder.join("sgconfig.yml"), "customLanguages:\n  mylang:\n    libraryPath: mylang.so\n    extensions: [mylang]\n").unwrap();
    fs::write(folder.join("example.js"), "console.log(foo);\n").unwrap();
    fs::write(folder.join("names.yml"), "id: names\nlanguage: JavaScript\nmessage: matched name\nseverity: warning\nrule:\n  kind: identifier\n").unwrap();
    fs::write(folder.join("other.yml"), "id: other\nlanguage: JavaScript\nmessage: other name\nseverity: warning\nrule:\n  kind: identifier\n").unwrap();
    fs::write(folder.join("tao.toml"), "version = 1\n[[rule]]\nid = 'first'\nengine = 'ast-grep'\ncheck = 'names.yml'\nfix = 'f'\n[[rule]]\nid = 'second'\nengine = 'ast-grep'\ncheck = 'other.yml'\nfix = 'f'\n").unwrap();
    let file = read_rule_file::read_rule_file(&folder.join("tao.toml")).unwrap();
    let outcomes: Vec<_> = run_rules_versioned_at(&file, &folder, &[], None, disk_ports::disk_ports()).runs.into_iter().map(|run| run.outcome).collect();
    let config = folder.join("sgconfig.yml").display().to_string();
    let plain = config.strip_prefix(r"\\?\").unwrap_or(&config);
    let why = format!("{plain} declares customLanguages, which can load native code; cctao does not run ast-grep there");
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(outcomes, vec![
        RuleOutcome::Failed { rule: "first".into(), engine: Engine::AstGrep, code: None, stderr: why.clone(), errors: Vec::new() },
        RuleOutcome::Failed { rule: "second".into(), engine: Engine::AstGrep, code: None, stderr: why, errors: Vec::new() },
    ]);
}

#[test]
fn a_linked_sgconfig_is_refused() {
    let folder = std::env::temp_dir().join(format!("engines-zit-{}-sgconfig-link", std::process::id()));
    fs::create_dir(&folder).unwrap();
    let folder = fs::canonicalize(folder).unwrap();
    fs::write(folder.join("target.yml"), "customLanguages: {}\n").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("target.yml", folder.join("sgconfig.yml")).unwrap();
    #[cfg(windows)]
    std::os::windows::fs::symlink_file(folder.join("target.yml"), folder.join("sgconfig.yml")).unwrap();
    fs::write(folder.join("example.js"), "console.log(foo);\n").unwrap();
    fs::write(folder.join("names.yml"), "id: names\nlanguage: JavaScript\nmessage: matched name\nseverity: warning\nrule:\n  kind: identifier\n  regex: '^foo$'\n").unwrap();
    fs::write(folder.join("tao.toml"), "version = 1\n[[rule]]\nid = 'names'\nengine = 'ast-grep'\ncheck = 'names.yml'\nfix = 'f'\n").unwrap();
    let file = read_rule_file::read_rule_file(&folder.join("tao.toml")).unwrap();
    let outcomes: Vec<_> = run_rules_versioned_at(&file, &folder, &[], None, disk_ports::disk_ports()).runs.into_iter().map(|run| run.outcome).collect();
    let config = folder.join("sgconfig.yml").display().to_string();
    let plain = config.strip_prefix(r"\\?\").unwrap_or(&config);
    let why = format!("cannot read {plain}: a link, not followed; cctao does not run ast-grep there");
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(outcomes, vec![RuleOutcome::Failed { rule: "names".into(), engine: Engine::AstGrep, code: None, stderr: why, errors: Vec::new() }]);
}

#[test]
fn a_case_folded_sgconfig_is_found_where_the_file_system_folds_case() {
    let folder = std::env::temp_dir().join(format!("engines-zit-{}-sgconfig-case", std::process::id()));
    fs::create_dir(&folder).unwrap();
    let folder = fs::canonicalize(folder).unwrap();
    git::git(&folder, &["init", "-q"], b"");
    fs::write(folder.join("SGCONFIG.YML"), "customLanguages: {}\n").unwrap();
    let folded = folder.join("sgconfig.yml").exists();
    fs::write(folder.join("example.js"), "console.log(foo);\n").unwrap();
    fs::write(folder.join("names.yml"), "id: names\nlanguage: JavaScript\nmessage: matched name\nseverity: warning\nrule:\n  kind: identifier\n  regex: '^foo$'\n").unwrap();
    fs::write(folder.join("tao.toml"), "version = 1\n[[rule]]\nid = 'names'\nengine = 'ast-grep'\ncheck = 'names.yml'\nfix = 'f'\n").unwrap();
    let file = read_rule_file::read_rule_file(&folder.join("tao.toml")).unwrap();
    let outcomes: Vec<_> = run_rules_versioned_at(&file, &folder, &[], None, disk_ports::disk_ports()).runs.into_iter().map(|run| run.outcome).collect();
    let config = folder.join("sgconfig.yml").display().to_string();
    let plain = config.strip_prefix(r"\\?\").unwrap_or(&config);
    let why = format!("{plain} declares customLanguages, which can load native code; cctao does not run ast-grep there");
    fs::remove_dir_all(&folder).unwrap();
    if folded {
        assert_eq!(outcomes, vec![RuleOutcome::Failed { rule: "names".into(), engine: Engine::AstGrep, code: None, stderr: why, errors: Vec::new() }]);
    } else {
        assert_eq!(outcomes.len(), 1);
        let RuleOutcome::Findings(findings) = &outcomes[0] else { panic!("expected finding: {outcomes:?}") };
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].path, RelPath::new("example.js"));
        assert_eq!(findings[0].line(), Some(1));
        assert_eq!(findings[0].what, "matched name");
    }
}

#[test]
fn rejected_embedded_ast_grep_yaml_reports_engine_failure_with_exit_code() {
    let outcomes = embedded_outcomes("embedded-invalid", UNPARAMETERIZED_RULE, BROKEN_YAML, None);
    assert_eq!(outcomes.len(), 1, "{outcomes:?}");
    let RuleOutcome::Failed { rule, engine, code, stderr, .. } = &outcomes[0] else {
        panic!("expected failure, got {:?}", outcomes[0]);
    };
    assert_eq!(rule, "embedded");
    assert_eq!(*engine, Engine::AstGrep);
    assert!(code.is_some_and(|code| code != 0), "exit code: {code:?}");
    assert!(stderr.contains("NotALanguage"), "stderr: {stderr}");
}
