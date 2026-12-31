// codechi:test zit
#[path = "support/disk_ports.rs"]
mod disk_ports;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use engines::ruff::{ruff_project_rule_read, ruff_settings_file, ruff_settings_passed, settings_not_read, silenced_by_settings, SilencerSource, RUFF_PROJECT};
use engines::{availability_in, run_rules_versioned_at, Availability, NotAvailableCause, RuleRun};
use rules::{Engine, RelPath, RuleFile, RuleOutcome};

#[path = "support/env_guard.rs"]
mod env_guard;
#[path = "support/git.rs"]
mod git_support;

static NEXT: AtomicUsize = AtomicUsize::new(0);
static LOCK: Mutex<()> = Mutex::new(());

struct Project(PathBuf);

impl Project {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "engines-ruff-settings-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        let project = Self(fs::canonicalize(path).unwrap());
        git_support::git(&project.0, &["init", "-q"], b"");
        fs::create_dir(project.0.join("tests")).unwrap();
        fs::create_dir(project.0.join("sub")).unwrap();
        fs::write(project.0.join("main.py"), "import os\nl = 1\nif l == None:\n    pass\n").unwrap();
        fs::write(project.0.join("tests/test_a.py"), "import os\n").unwrap();
        fs::write(project.0.join("ruff.toml"),
            "[lint]\nselect = [\"F\"]\nignore = [\"E741\"]\n[lint.per-file-ignores]\n\"tests/*\" = [\"F401\"]\n"
        ).unwrap();
        fs::write(project.0.join("sub/ruff.toml"), "[lint]\nselect = [\"E\"]\n").unwrap();
        project
    }

    fn rules(&self, preference: &str) -> RuleFile {
        let text = format!(
            "version = 1\nsettings_win = \"{preference}\"\n[[rule]]\nid = \"e7\"\nengine = \"ruff\"\ncheck = \"E7\"\nfix = \"Fix E7.\"\n[rule.params]\nignore = [\"E711\"]\n"
        );
        fs::write(self.0.join("tao.toml"), &text).unwrap();
        git_support::git(&self.0, &["add", "."], b"");
        RuleFile::parse(&text, &self.0).unwrap()
    }
}

impl Drop for Project {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

fn assert_merge(preference: &str, e741_reported: bool) {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let project = Project::new();
    assert_eq!(availability_in(Engine::Ruff, &project.0, disk_ports::disk_ports()), Availability::Available, "{preference}");
    let mut file = project.rules(preference);
    let project_rule = ruff_project_rule_read(&file, &project.0, disk_ports::disk_ports()).unwrap().expect("project selectors create a rule");
    assert_eq!(project_rule.id, "ruff-project");
    file.rules.push(project_rule);
    let checked = run_rules_versioned_at(&file, &project.0, &[], None, disk_ports::disk_ports());
    assert_eq!(checked.runs.len(), 2, "{preference}: {:?}", checked.runs);

    let e7 = checked.runs.iter().find(|run| run.rule == "e7").unwrap();
    let RuleOutcome::Findings(e7_findings) = &e7.outcome else { panic!("{preference}: {:?}", e7.outcome) };
    assert_eq!(e7_findings.len(), usize::from(e741_reported), "{preference}: {e7_findings:?}");
    if e741_reported {
        assert_eq!(e7_findings[0].path, RelPath::new("main.py"));
        assert_eq!(e7_findings[0].line(), Some(2));
        assert_eq!(e7_findings[0].rule, "e7");
    }

    let project_run = checked.runs.iter().find(|run| run.rule == RUFF_PROJECT).unwrap();
    let RuleOutcome::Findings(findings) = &project_run.outcome else { panic!("{preference}: {:?}", project_run.outcome) };
    assert_eq!(findings.len(), 1, "{preference}: {findings:?}");
    assert_eq!(findings[0].rule, RUFF_PROJECT);
    assert_eq!(findings[0].path, RelPath::new("main.py"));
    assert_eq!(findings[0].line(), Some(1));
    assert_eq!(findings[0].fix, "Follow ruff's advice for F401, or turn it off in tao.toml.");

    let silenced = silenced_by_settings(&file, &project.0.join("tao.toml"), &project.0, &[], &checked, disk_ports::disk_ports()).unwrap();
    let mut actual: Vec<_> = silenced.iter().map(|entry| (
        match &entry.source { SilencerSource::Project => "project", SilencerSource::Tao => "tao" },
        entry.file.as_path(), entry.setting.as_str(), entry.entry.as_str(), entry.rule.as_str(), entry.silenced,
    )).collect();
    let ruff_file = project.0.join("ruff.toml");
    let rule_file = project.0.join("tao.toml");
    let mut expected = vec![
        ("tao", rule_file.as_path(), "ignore", "E711", "e7", 1),
        ("project", ruff_file.as_path(), "lint.per-file-ignores", "tests/*", "ruff-project", 1),
    ];
    if !e741_reported {
        expected.push(("project", ruff_file.as_path(), "lint.ignore", "E741", "e7", 1));
    }
    actual.sort();
    expected.sort();
    assert_eq!(actual, expected, "{preference}");
}

macro_rules! merge_case {
    ($name:ident, $preference:literal, $e741_reported:literal) => {
        #[test]
        fn $name() { assert_merge($preference, $e741_reported); }
    };
}

merge_case!(merge_project_preference, "project", false);
merge_case!(merge_tao_preference, "tao", true);

#[test]
fn ruff_settings_passed_rows() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut failed = Vec::new();
    use engines::{CheckedRules, EnginePorts, EnvVars, ProbeMemo};
    use ports::{FileError, PathEnv};
    use ports_fakes::{FakeFiles, FakeProcesses, FakeRepo, FilesOp};
    use std::path::Path;

    let root = Path::new(if cfg!(windows) { "C:\\" } else { "/" }).join("w");
    let repo = root.join("r");
    let app = root.join("app");
    let complete = RuleOutcome::Findings(vec![]);
    let failure = RuleOutcome::Failed { rule: "r".into(), engine: Engine::Ruff, code: Some(2), stderr: "invalid".into(), errors: Vec::new() };
    let linked = || FakeFiles::new().with_folder(&app).with_link(&repo, ".").with_file(root.join("ruff.toml"), "");
    let plain = || FakeFiles::new().with_folder(&repo).with_folder(repo.join("app"));
    for (name, engine, outcome, unresolved, mut files, expected) in [
        ("failed run", Engine::Ruff, Some(failure), false, linked(), vec![]),
        ("absent run", Engine::Ruff, None, false, linked(), vec![]),
        ("completed Clippy", Engine::Clippy, Some(complete.clone()), false, linked(), vec![]),
        ("root resolved", Engine::Ruff, Some(complete.clone()), false, linked(), vec![root.join("ruff.toml")]),
        ("root unresolved", Engine::Ruff, Some(complete.clone()), true, linked(), vec![]),
        ("root unresolved, settings in the folder", Engine::Ruff, Some(complete.clone()), true,
            linked().with_file(app.join("ruff.toml"), ""), vec![app.join("ruff.toml")]),
        ("unresolved, settings above the supplied path", Engine::Ruff, Some(complete.clone()), true,
            plain().with_file(root.join("ruff.toml"), ""), vec![]),
        ("unresolved, settings at the supplied path", Engine::Ruff, Some(complete), true,
            plain().with_file(repo.join("ruff.toml"), ""), vec![repo.join("ruff.toml")]),
    ] {
        let case = std::panic::catch_unwind(|| {
            if unresolved { files = files.with_failing_call(FilesOp::ResolveDir, 2, FileError::NotFound); }
            let mut file = RuleFile::parse("version = 1\n", Path::new("app")).unwrap();
            let mut rule = rules::Rule::new("r", engine, "E7");
            if engine == Engine::Clippy { rule.config = Some("other.toml".into()); }
            file.rules.push(rule);
            let checked = CheckedRules {
                runs: outcome.into_iter().map(|result| RuleRun::new("r".into(), engine, result, None)).collect(),
                engines: vec![],
            };
            let ports = EnginePorts {
                repo: &FakeRepo::new(), files: &files, processes: &FakeProcesses::new(),
                env: &PathEnv::default(), memo: &ProbeMemo::default(), vars: &EnvVars::default(),
                jobs: None, worker_runs: None,
            };
            assert_eq!(ruff_settings_passed(&file, &repo, &checked, ports), Ok(expected), "{name}");
        });
        if case.is_err() { failed.push(name); }
    }
    for name in ["ordered and deduplicated", "isolated", "missing folder", "not available", "no files", "ran", "repo not canonical"] {
        let case = std::panic::catch_unwind(|| {
            let project = Project::new();
            let mut file = project.rules("project");
            if name == "no files" {
                let text = "version = 1\n[[rule]]\nid = 'e7'\nengine = 'ruff'\ncheck = 'E7'\npaths = ['missing/**']\nfix = 'fix'\n";
                file = RuleFile::parse(text, &project.0).unwrap();
            } else if name == "ordered and deduplicated" {
                let mut own = file.rules[0].clone();
                own.id = "own".into();
                own.config = Some("sub/ruff.toml".into());
                let mut another_own = own.clone();
                another_own.id = "another-own".into();
                let mut other_engine = own.clone();
                other_engine.id = "other".into();
                other_engine.engine = Engine::Clippy;
                other_engine.config = Some("other.toml".into());
                file.rules = vec![other_engine, own, file.rules[0].clone(), another_own];
            } else if name == "isolated" {
                fs::remove_file(project.0.join("ruff.toml")).unwrap();
                fs::remove_file(project.0.join("sub/ruff.toml")).unwrap();
            }
            let mut checked = run_rules_versioned_at(&file, &project.0, &[], None, disk_ports::disk_ports());
            if name == "not available" {
                checked.runs = vec![RuleRun::new("e7".into(), Engine::Ruff, RuleOutcome::NotAvailable {
                    rule: "e7".into(), engine: Engine::Ruff, why: "ruff not found on PATH".into(),
                }, None).with_cause(NotAvailableCause::EngineNotOnPath)];
            }
            if name == "no files" { assert!(checked.runs[0].no_files.is_some(), "{name}: {:?}", checked.runs); }
            if name == "ran" { assert!(matches!(checked.runs[0].outcome, RuleOutcome::Findings(_)) && checked.runs[0].no_files.is_none(), "{name}: {:?}", checked.runs); }
            match name {
                "repo not canonical" => {
                    assert!(matches!(checked.runs[0].outcome, RuleOutcome::Findings(_)) && checked.runs[0].no_files.is_none(), "{name}: {:?}", checked.runs);
                    #[cfg(windows)]
                    let repo = program_path::strip_verbatim_disk(&project.0).join("tests").join("..");
                    #[cfg(not(windows))]
                    let repo = project.0.join("tests").join("..");
                    file.folder = "tests".into();
                    assert_eq!(ruff_settings_passed(&file, &repo, &checked, disk_ports::disk_ports()).unwrap(),
                        vec![project.0.join("ruff.toml")], "{name}");
                }
                "missing folder" => {
                    file.folder = "gone".into();
                    let err = ruff_settings_passed(&file, &project.0, &checked, disk_ports::disk_ports()).unwrap_err();
                    assert!(err.starts_with("cannot resolve the rule file's folder"), "{name}: {err}");
                }
                "isolated" | "not available" | "no files" => assert_eq!(ruff_settings_passed(&file, &project.0, &checked, disk_ports::disk_ports()).unwrap(), Vec::<PathBuf>::new(), "{name}"),
                "ran" => assert_eq!(ruff_settings_passed(&file, &project.0, &checked, disk_ports::disk_ports()).unwrap(), vec![project.0.join("ruff.toml")], "{name}"),
                _ => assert_eq!(ruff_settings_passed(&file, &project.0, &checked, disk_ports::disk_ports()).unwrap(),
                    vec![project.0.join("sub/ruff.toml"), project.0.join("ruff.toml")], "{name}"),
            }
        });
        if case.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn project_ignore_counts_only_with_project_rule() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut failed = Vec::new();
    for (include_project, expected) in [(true, 1), (false, 0)] {
        let row = std::panic::catch_unwind(|| {
            let project = Project::new();
            fs::write(project.0.join("ruff.toml"), "[lint]\nselect = ['F']\nignore = ['F401']\n").unwrap();
            fs::write(project.0.join("main.py"), "import os\n").unwrap();
            fs::remove_file(project.0.join("tests/test_a.py")).unwrap();
            let mut file = project.rules("project");
            if include_project {
                file.rules.push(ruff_project_rule_read(&file, &project.0, disk_ports::disk_ports()).unwrap().unwrap());
            }
            let checked = run_rules_versioned_at(&file, &project.0, &[], None, disk_ports::disk_ports());
            let silenced = silenced_by_settings(&file, &project.0.join("tao.toml"), &project.0, &[], &checked, disk_ports::disk_ports()).unwrap();
            let entries: Vec<_> = silenced.iter().filter(|entry| entry.source == SilencerSource::Project
                && entry.setting == "lint.ignore" && entry.entry == "F401" && entry.rule == RUFF_PROJECT).collect();
            assert_eq!(entries.len(), expected, "include_project={include_project}: {silenced:?}");
            if include_project {
                assert_eq!(entries[0].file, project.0.join("ruff.toml"));
                assert_eq!(entries[0].silenced, 1);
            }
        });
        if row.is_err() { failed.push(include_project); }
    }
    assert!(failed.is_empty(), "failed include_project rows: {failed:?}");
}

#[test]
fn settings_discovery_and_deeper_file_not_read() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let project = Project::new();
    let file = project.rules("project");
    assert_eq!(ruff_settings_file(&project.0, &project.0, disk_ports::disk_ports().files), Some(project.0.join("ruff.toml")));
    assert_eq!(settings_not_read(&file, &project.0, disk_ports::disk_ports()).unwrap(), vec![RelPath::new("sub/ruff.toml")]);
}

#[cfg(unix)]
#[test]
fn ruff_settings_file_prefers_an_unreadable_nearer_file() {
    use std::os::unix::fs::PermissionsExt;

    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let project = Project::new();
    let folder = project.0.join("sub");
    let nearer = folder.join("ruff.toml");
    fs::set_permissions(&nearer, fs::Permissions::from_mode(0o000)).unwrap();
    assert!(fs::read(&nearer).is_err(), "permissions did not hold; running as root cannot prove this test");
    assert_eq!(ruff_settings_file(&folder, &project.0, disk_ports::disk_ports().files), Some(nearer));
}

#[cfg(unix)]
#[test]
fn settings_not_read_names_unreadable_pyproject() {
    use std::os::unix::fs::PermissionsExt;

    struct RestorePermissions(PathBuf);
    impl Drop for RestorePermissions {
        fn drop(&mut self) {
            fs::set_permissions(&self.0, fs::Permissions::from_mode(0o644)).unwrap();
        }
    }

    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let project = Project::new();
    let file = project.rules("project");
    for folder in ["sub2", "sub3"] {
        fs::create_dir(project.0.join(folder)).unwrap();
        fs::write(project.0.join(folder).join("pyproject.toml"), "[project]\nname = 'example'\n").unwrap();
    }
    let unreadable = project.0.join("sub2/pyproject.toml");
    let _restore = RestorePermissions(unreadable.clone());
    fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o000)).unwrap();
    assert!(fs::read(&unreadable).is_err(), "permissions did not hold; running as root cannot prove this test");
    assert_eq!(settings_not_read(&file, &project.0, disk_ports::disk_ports()).unwrap(),
        vec![RelPath::new("sub/ruff.toml"), RelPath::new("sub2/pyproject.toml")]);
}

#[test]
fn isolated_run_ignores_user_settings() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let project = Project::new();
    fs::remove_file(project.0.join("ruff.toml")).unwrap();
    fs::remove_file(project.0.join("sub/ruff.toml")).unwrap();
    fs::remove_file(project.0.join("tests/test_a.py")).unwrap();
    fs::write(project.0.join("main.py"), "import os\n").unwrap();
    let home = project.0.join("home");
    let xdg = project.0.join("xdg");
    for dir in [home.join(".config/ruff"), xdg.join("ruff")] {
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("ruff.toml"), "[lint]\nper-file-ignores = { \"*\" = [\"F401\"] }\n").unwrap();
    }
    let _home = env_guard::EnvGuard::set("HOME", &home);
    let _xdg = env_guard::EnvGuard::set("XDG_CONFIG_HOME", &xdg);
    assert_eq!(availability_in(Engine::Ruff, &project.0, disk_ports::disk_ports()), Availability::Available, "isolated");
    let text = "version = 1\n[[rule]]\nid = 'unused'\nengine = 'ruff'\ncheck = 'F401'\nfix = 'Remove unused import.'\n";
    fs::write(project.0.join("tao.toml"), text).unwrap();
    git_support::git(&project.0, &["add", "main.py", "tao.toml"], b"");
    let file = RuleFile::parse(text, &project.0).unwrap();
    let checked = run_rules_versioned_at(&file, &project.0, &[], None, disk_ports::disk_ports());
    assert_eq!(checked.runs.len(), 1, "isolated: {:?}", checked.runs);
    let RuleOutcome::Findings(findings) = &checked.runs[0].outcome else { panic!("isolated: {:?}", checked.runs[0].outcome) };
    assert_eq!(findings.len(), 1, "isolated: {findings:?}");
    assert_eq!(findings[0].rule, "unused", "isolated");
    assert_eq!(findings[0].path, RelPath::new("main.py"), "isolated");
    assert_eq!(findings[0].line(), Some(1), "isolated");
}

fn assert_subfolder_glob(preference: &str, root_settings: &str, base_settings: Option<&str>) {
    let path = std::env::temp_dir().join(format!(
        "engines-ruff-glob-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&path).unwrap();
    let project = Project(fs::canonicalize(path).unwrap());
    git_support::git(&project.0, &["init", "-q"], b"");
    for dir in ["sub/tests", "tests"] { fs::create_dir_all(project.0.join(dir)).unwrap(); }
    for file in ["sub/tests/x.py", "sub/a.py", "tests/x.py"] {
        fs::write(project.0.join(file), "import os\n").unwrap();
    }
    fs::write(project.0.join("ruff.toml"), root_settings).unwrap();
    if let Some(base) = base_settings {
        fs::create_dir(project.0.join("config")).unwrap();
        fs::write(project.0.join("config/base.toml"), base).unwrap();
    }
    let text = format!("version = 1\nsettings_win = '{preference}'\n[[rule]]\nid = 'unused'\nengine = 'ruff'\ncheck = 'F401'\nfix = 'Remove unused import.'\n[rule.params]\nper_file_ignores = {{ 'tests/*' = ['F401'] }}\n");
    let rule_path = project.0.join("sub/tao.toml");
    fs::write(&rule_path, &text).unwrap();
    git_support::git(&project.0, &["add", "."], b"");
    assert_eq!(availability_in(Engine::Ruff, &project.0, disk_ports::disk_ports()), Availability::Available);
    let file = RuleFile::parse(&text, &project.0.join("sub")).unwrap();
    let checked = run_rules_versioned_at(&file, &project.0, &[], None, disk_ports::disk_ports());
    assert_eq!(checked.runs.len(), 1, "{preference}: {:?}", checked.runs);
    let RuleOutcome::Findings(findings) = &checked.runs[0].outcome else { panic!("{preference}: {:?}", checked.runs[0].outcome) };
    assert_eq!(findings.iter().map(|finding| finding.path.clone()).collect::<Vec<_>>(), vec![RelPath::new("a.py")], "{preference}: {findings:?}");
    let silenced = silenced_by_settings(&file, &rule_path, &project.0, &[], &checked, disk_ports::disk_ports()).unwrap();
    assert!(silenced.iter().any(|entry| entry.source == SilencerSource::Tao && entry.entry == "tests/*" && entry.setting == "per_file_ignores" && entry.rule == "unused" && entry.silenced == 1), "{preference}: {silenced:?}");
}

#[test]
fn extended_project_glob_resolves_from_the_run_folder() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let project = Project::new();
    fs::create_dir(project.0.join("sub/tests")).unwrap();
    fs::write(project.0.join("ruff-base.toml"), "[lint]\nselect = [\"F\"]\n[lint.per-file-ignores]\n\"tests/*\" = [\"F401\"]\n").unwrap();
    fs::write(project.0.join("sub/ruff.toml"), "extend = \"../ruff-base.toml\"\n").unwrap();
    for path in ["sub/tests/x.py", "sub/a.py"] {
        fs::write(project.0.join(path), "import os\n").unwrap();
    }
    let text = "version = 1\nsettings_win = 'project'\n[[rule]]\nid = 'unused'\nengine = 'ruff'\ncheck = 'F401'\nfix = 'Remove unused import.'\n";
    let rule_path = project.0.join("sub/tao.toml");
    fs::write(&rule_path, text).unwrap();
    git_support::git(&project.0, &["add", "."], b"");
    assert_eq!(availability_in(Engine::Ruff, &project.0, disk_ports::disk_ports()), Availability::Available);
    let file = RuleFile::parse(text, &project.0.join("sub")).unwrap();
    let checked = run_rules_versioned_at(&file, &project.0, &[], None, disk_ports::disk_ports());
    assert_eq!(checked.runs.len(), 1, "{:?}", checked.runs);
    let RuleOutcome::Findings(findings) = &checked.runs[0].outcome else { panic!("{:?}", checked.runs[0].outcome) };
    assert_eq!(findings.iter().map(|finding| finding.path.clone()).collect::<Vec<_>>(), vec![RelPath::new("a.py")], "{findings:?}");
    let silenced = silenced_by_settings(&file, &rule_path, &project.0, &[], &checked, disk_ports::disk_ports()).unwrap();
    let actual: Vec<_> = silenced.iter().map(|entry| (entry.source, entry.file.as_path(), entry.setting.as_str(), entry.entry.as_str(), entry.rule.as_str(), entry.silenced)).collect();
    let base = project.0.join("ruff-base.toml");
    assert_eq!(actual, vec![(SilencerSource::Project, base.as_path(), "lint.per-file-ignores", "tests/*", "unused", 1)]);
}

#[test]
fn subfolder_tao_glob_with_project_settings() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    assert_subfolder_glob("project", "[lint]\nselect = [\"E\"]\n", None);
}

#[test]
fn subfolder_tao_glob_with_extended_tao_settings() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    assert_subfolder_glob("tao", "extend = \"config/base.toml\"\n", Some("[lint]\nselect = [\"E\"]\n[lint.per-file-ignores]\n\"nothing/*\" = [\"E501\"]\n"));
}

#[test]
fn rule_file_below_top_searches_up_to_repo_top() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let path = std::env::temp_dir().join(format!(
        "engines-ruff-root-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&path).unwrap();
    let project = Project(fs::canonicalize(path).unwrap());
    let top = &project.0;
    git_support::git(top, &["init", "-q"], b"");
    fs::create_dir(top.join("pkg")).unwrap();
    fs::write(top.join("pkg/a.py"), "import os\nx = 1\nif x == None:\n    pass\n").unwrap();
    fs::write(top.join("ruff.toml"), "[lint]\nselect = [\"F\"]\nignore = [\"E711\"]\n").unwrap();
    let text = "version = 1\nsettings_win = 'project'\n[[rule]]\nid = 'none'\nengine = 'ruff'\ncheck = 'E711'\nfix = 'Use is None.'\n";
    for folder in [top.clone(), top.join("pkg")] { fs::write(folder.join("tao.toml"), text).unwrap(); }
    git_support::git(top, &["add", "."], b"");
    assert_eq!(availability_in(Engine::Ruff, top, disk_ports::disk_ports()), Availability::Available);
    let settings = top.join("ruff.toml");
    for (folder, repo, found, project_path, e711) in [
        (top.clone(), top.clone(), Some(settings.clone()), Some("pkg/a.py"), false),
        (top.join("pkg"), top.clone(), Some(settings.clone()), Some("a.py"), false),
        (top.join("pkg"), top.join("pkg"), None, None, true),
    ] {
        assert_eq!(ruff_settings_file(&folder, &repo, disk_ports::disk_ports().files), found, "folder {folder:?}, repo {repo:?}");
        let mut file = RuleFile::parse(text, &folder).unwrap();
        if let Some(rule) = ruff_project_rule_read(&file, &repo, disk_ports::disk_ports()).unwrap() {
            file.rules.push(rule);
        }
        let checked = run_rules_versioned_at(&file, &repo, &[], None, disk_ports::disk_ports());
        assert_eq!(checked.runs.len(), if e711 { 1 } else { 2 }, "{folder:?}: {:?}", checked.runs);
        let run = checked.runs.iter().find(|run| run.rule == "none").unwrap();
        let RuleOutcome::Findings(findings) = &run.outcome else { panic!("{:?}", run.outcome) };
        let actual: Vec<_> = findings.iter().map(|f| (f.rule.as_str(), f.path.clone(), f.line(), f.fix.as_str())).collect();
        let expected = if e711 { vec![("none", RelPath::new("a.py"), Some(3), "Use is None.")] } else { vec![] };
        assert_eq!(actual, expected, "folder {folder:?}, repo {repo:?}");
        if let Some(path) = project_path {
            let run = checked.runs.iter().find(|run| run.rule == RUFF_PROJECT).unwrap();
            let RuleOutcome::Findings(findings) = &run.outcome else { panic!("{:?}", run.outcome) };
            let actual: Vec<_> = findings.iter().map(|f| (f.rule.as_str(), f.path.clone(), f.line(), f.fix.as_str())).collect();
            assert_eq!(actual, vec![("ruff-project", RelPath::new(path), Some(1), "Follow ruff's advice for F401, or turn it off in tao.toml.")]);
        }
        let silenced = silenced_by_settings(&file, &folder.join("tao.toml"), &repo, &[], &checked, disk_ports::disk_ports()).unwrap();
        let actual: Vec<_> = silenced.iter().map(|entry| (entry.source, entry.file.as_path(), entry.setting.as_str(), entry.entry.as_str(), entry.rule.as_str(), entry.silenced)).collect();
        let expected = if e711 { vec![] } else { vec![(SilencerSource::Project, settings.as_path(), "lint.ignore", "E711", "none", 1)] };
        assert_eq!(actual, expected, "folder {folder:?}, repo {repo:?}");
    }
}
