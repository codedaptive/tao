use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use engines::ruff::{ruff_project_rule, ruff_settings_file, settings_not_read, silenced_by_settings, SilencerSource, RUFF_PROJECT};
use engines::{availability_in, run_rules_versioned_at, Availability};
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
    assert_eq!(availability_in(Engine::Ruff, &project.0), Availability::Available, "{preference}");
    let mut file = project.rules(preference);
    let project_rule = ruff_project_rule(&file, &project.0).expect("project selectors create a rule");
    assert_eq!(project_rule.id, "ruff-project");
    file.rules.push(project_rule);
    let checked = run_rules_versioned_at(&file, &project.0, &[], None);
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

    let silenced = silenced_by_settings(&file, &project.0.join("tao.toml"), &project.0, &[], &checked).unwrap();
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
fn settings_discovery_and_deeper_file_not_read() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let project = Project::new();
    let file = project.rules("project");
    assert_eq!(ruff_settings_file(&project.0, &project.0), Some(project.0.join("ruff.toml")));
    assert_eq!(settings_not_read(&file, &project.0).unwrap(), vec![RelPath::new("sub/ruff.toml")]);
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
    assert_eq!(availability_in(Engine::Ruff, &project.0), Availability::Available, "isolated");
    let text = "version = 1\n[[rule]]\nid = 'unused'\nengine = 'ruff'\ncheck = 'F401'\nfix = 'Remove unused import.'\n";
    fs::write(project.0.join("tao.toml"), text).unwrap();
    git_support::git(&project.0, &["add", "main.py", "tao.toml"], b"");
    let file = RuleFile::parse(text, &project.0).unwrap();
    let checked = run_rules_versioned_at(&file, &project.0, &[], None);
    assert_eq!(checked.runs.len(), 1, "isolated: {:?}", checked.runs);
    let RuleOutcome::Findings(findings) = &checked.runs[0].outcome else { panic!("isolated: {:?}", checked.runs[0].outcome) };
    assert_eq!(findings.len(), 1, "isolated: {findings:?}");
    assert_eq!(findings[0].rule, "unused", "isolated");
    assert_eq!(findings[0].path, RelPath::new("main.py"), "isolated");
    assert_eq!(findings[0].line(), Some(1), "isolated");
}
