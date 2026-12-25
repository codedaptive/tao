// codechi:test zit
#[path = "support/disk_ports.rs"]
mod disk_ports;
#[path = "support/cargo_isolated.rs"]
mod cargo_isolated;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use engines::{no_file_rules, run_rules_versioned_at, NoFileRule, NotAvailableCause};
use rules::{Engine, RelPath, RuleOutcome};

#[path = "support/git.rs"]
mod git_support;
#[path = "support/git_only_path.rs"]
mod git_only_path;
#[path = "support/read_rule_file.rs"]
mod read_rule_file;

static LOCK: Mutex<()> = Mutex::new(());
const CORE: &str = "[package]\nname = \"core\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nweb = { path = \"../../apps/web\" }\n";
const WEB: &str = "[package]\nname = \"web\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nutil = { path = \"../../libs/util\" }\n";
const UTIL: &str = "[package]\nname = \"util\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
const WORKSPACE: &str = "[workspace]\nmembers = [\"libs/core\", \"libs/util\", \"apps/web\"]\nresolver = \"2\"\n";
const PROBE: &str = "[package]\nname = \"probe\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
const SWIFT_CORE: &str = "// swift-tools-version:5.9\nimport PackageDescription\n\nlet package = Package(name: \"Core\", dependencies: [.package(path: \"../../apps/App\")], targets: [])\n";
const SWIFT_APP: &str = "// swift-tools-version:5.9\nimport PackageDescription\n\nlet package = Package(name: \"App\", dependencies: [], targets: [])\n";

struct TempFolder(PathBuf);

impl TempFolder {
    fn new(case: &str, purpose: &str) -> Self {
        let path = std::env::temp_dir().join(format!("engines-zit-{}-layers-{case}-{purpose}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(fs::canonicalize(path).unwrap())
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

struct LinkGuard(PathBuf);

impl Drop for LinkGuard {
    fn drop(&mut self) {
        #[cfg(unix)]
        fs::remove_file(&self.0).unwrap();
        #[cfg(windows)]
        fs::remove_dir(&self.0).unwrap();
    }
}

struct EnvGuard {
    offline: Option<OsString>,
    path: Option<OsString>,
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        for (key, value) in [("CARGO_NET_OFFLINE", &self.offline), ("PATH", &self.path)] {
            match value {
                Some(value) => std::env::set_var(key, value),
                None => std::env::remove_var(key),
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Case {
    CargoLayers,
    SwiftLayers,
    CargoLayersNoncanonical,
    SwiftLayersNoncanonical,
    CargoDependencyLink,
    SwiftDependencyLink,
    CargoAbsent,
    SwiftAbsent,
    NoManifest,
}

/// Set on the child process that runs one PATH-narrowed case: the name of that case's test.
const GIT_ONLY_CASE: &str = "ENGINES_LAYERS_GIT_ONLY_CASE";

fn run_in_child(name: &str) {
    let out = procio::run(&procio::Cmd {
        args: vec!["--exact".into(), name.into(), "--test-threads=1".into()],
        env: vec![(GIT_ONLY_CASE.into(), name.into())],
        ..procio::Cmd::new(std::env::current_exe().unwrap())
    }, &host::SystemClock::default()).unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.code, Some(0), "{name}: {stdout}{}", String::from_utf8_lossy(&out.stderr));
    assert!(stdout.contains("1 passed"), "{name}: {stdout}");
}

/// Writes `text` at `rel` under `repo`, making its folders, and adds it to git's index.
fn write(repo: &Path, rel: &str, text: &str) {
    let path = repo.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
    git_support::git(repo, &["add", "-f", rel], b"");
}

/// Writes the case's packages into `repo`.
fn write_packages(repo: &Path, case: Case) {
    match case {
        Case::CargoLayers | Case::CargoLayersNoncanonical => {
            write(repo, "Cargo.toml", WORKSPACE);
            for (folder, manifest) in [("libs/core", CORE), ("libs/util", UTIL), ("apps/web", WEB)] {
                write(repo, &format!("{folder}/Cargo.toml"), manifest);
                write(repo, &format!("{folder}/src/lib.rs"), "");
            }
        }
        Case::SwiftLayers | Case::SwiftLayersNoncanonical => {
            write(repo, "libs/Core/Package.swift", SWIFT_CORE);
            write(repo, "apps/App/Package.swift", SWIFT_APP);
        }
        Case::CargoDependencyLink => {
            write(repo, "libs/core/Cargo.toml", &CORE.replace("../../apps/web", "../../link/web"));
            write(repo, "libs/core/src/lib.rs", "");
            write(repo, "apps/web/Cargo.toml", "[package]\nname = \"web\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
            write(repo, "apps/web/src/lib.rs", "");
        }
        Case::SwiftDependencyLink => {
            write(repo, "libs/Core/Package.swift", &SWIFT_CORE.replace("../../apps/App", "../../link/App"));
            write(repo, "apps/App/Package.swift", SWIFT_APP);
        }
        Case::CargoAbsent => {
            write(repo, "Cargo.toml", PROBE);
            write(repo, "src/lib.rs", "");
        }
        Case::SwiftAbsent => write(repo, "Package.swift", SWIFT_APP),
        Case::NoManifest => write(repo, "tracked.txt", "tracked\n"),
    }
}

/// Points PATH at git alone, through a folder `bin` in `repo` (`git_only_path` says how on each platform).
fn narrow_path(repo: &Path) {
    let bin = repo.join("bin");
    fs::create_dir(&bin).unwrap();
    std::env::set_var("PATH", git_only_path::git_only_path(&bin));
}

fn rel_paths(paths: &[&str]) -> Option<Vec<RelPath>> {
    Some(paths.iter().map(|p| RelPath::new(p)).collect())
}

fn check_case(name: &str, case: Case) {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let narrows_path = matches!(case, Case::CargoAbsent | Case::SwiftAbsent | Case::NoManifest);
    if narrows_path && std::env::var(GIT_ONLY_CASE).as_deref() != Ok(name) {
        return run_in_child(name);
    }
    let env = EnvGuard { offline: std::env::var_os("CARGO_NET_OFFLINE"), path: std::env::var_os("PATH") };
    let swift = matches!(case, Case::SwiftLayers | Case::SwiftLayersNoncanonical | Case::SwiftDependencyLink | Case::SwiftAbsent);
    let engine = if swift { Engine::SwiftPackage } else { Engine::CargoMetadata };
    if !swift {
        std::env::set_var("CARGO_NET_OFFLINE", "true");
    }
    let repo = TempFolder::new(name, "repo");
    git_support::git(&repo.0, &["init", "-q"], b"");
    write_packages(&repo.0, case);
    let dependency_link = if matches!(case, Case::CargoDependencyLink | Case::SwiftDependencyLink) {
        fs::write(repo.0.join(".git/info/exclude"), "link\n").unwrap();
        let path = repo.0.join("link");
        #[cfg(unix)]
        std::os::unix::fs::symlink(repo.0.join("apps"), &path).unwrap();
        #[cfg(windows)]
        assert!(std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&path)
            .arg(repo.0.join("apps"))
            .status().unwrap().success());
        Some(LinkGuard(path))
    } else {
        None
    };
    write(&repo.0, "tao.toml", &format!(
        "version = 1\nowner = \"probe\"\n[[rule]]\nid = \"layers\"\nengine = \"{}\"\ncheck = \"layers\"\npaths = [\"**\"]\nseverity = \"error\"\nfix = \"Depend only on packages in your own layer or below.\"\nparams = {{ layers = [\"libs\", \"apps\"] }}\n",
        engine.name()
    ));
    if narrows_path {
        narrow_path(&repo.0);
    }
    let noncanonical = matches!(case, Case::CargoLayersNoncanonical | Case::SwiftLayersNoncanonical);
    #[cfg(unix)]
    let link = if noncanonical {
        let path = repo.0.with_extension("link");
        std::os::unix::fs::symlink(&repo.0, &path).unwrap();
        Some(LinkGuard(path))
    } else {
        None
    };
    #[cfg(unix)]
    let repo_path = link.as_ref().map_or_else(|| repo.0.clone(), |link| link.0.clone());
    #[cfg(windows)]
    let repo_path = if noncanonical {
        let sub = repo.0.join("untracked-path-component");
        fs::create_dir(&sub).unwrap();
        sub.join("..")
    } else {
        repo.0.clone()
    };
    let file = read_rule_file::read_rule_file(&repo_path.join("tao.toml")).unwrap();
    let runs = run_rules_versioned_at(&file, &repo_path, &[], None, cargo_isolated::cargo_isolated(disk_ports::disk_ports(), &repo.0)).runs;
    let no_files = if matches!(case, Case::NoManifest) { no_file_rules(&file, &repo_path, disk_ports::disk_ports()) } else { vec![] };
    let left = ["Cargo.lock", "target", "libs/core/Cargo.lock", "libs/core/target", "apps/web/Cargo.lock", "apps/web/target", "libs/Core/.build", "apps/App/.build"]
        .into_iter().filter(|rel| repo.0.join(rel).exists()).collect::<Vec<_>>();
    drop(env);
    drop(dependency_link);
    #[cfg(unix)]
    drop(link);
    drop(repo);

    assert_eq!(left, Vec::<&str>::new(), "the run wrote into the repository");
    assert_eq!(runs.len(), 1, "{runs:?}");
    let run = &runs[0];
    assert_eq!(run.rule, "layers");
    assert_eq!(run.engine, engine);
    match case {
        Case::CargoLayers | Case::SwiftLayers | Case::CargoLayersNoncanonical | Case::SwiftLayersNoncanonical | Case::CargoDependencyLink | Case::SwiftDependencyLink => {
            let (path, what, files) = if swift {
                ("libs/Core/Package.swift", "libs/Core (layer libs) depends on apps/App (layer apps), a higher layer",
                    rel_paths(&["apps/App/Package.swift", "libs/Core/Package.swift"]))
            } else if matches!(case, Case::CargoDependencyLink) {
                ("libs/core/Cargo.toml", "libs/core (layer libs) depends on apps/web (layer apps), a higher layer",
                    rel_paths(&["apps/web/Cargo.toml", "libs/core/Cargo.toml"]))
            } else {
                ("libs/core/Cargo.toml", "libs/core (layer libs) depends on apps/web (layer apps), a higher layer",
                    rel_paths(&["Cargo.toml", "apps/web/Cargo.toml", "libs/core/Cargo.toml", "libs/util/Cargo.toml"]))
            };
            assert_eq!(run.not_available_cause, None);
            let RuleOutcome::Findings(findings) = &run.outcome else { panic!("expected findings: {run:?}") };
            assert_eq!(findings.len(), 1, "{findings:?}");
            assert_eq!(findings[0].rule, "layers");
            assert_eq!(findings[0].engine, engine);
            assert_eq!(findings[0].path, RelPath::new(path));
            assert_eq!(findings[0].line(), None);
            assert_eq!(findings[0].what, what);
            assert_eq!(run.files, files);
        }
        Case::CargoAbsent | Case::SwiftAbsent => {
            let expected = if swift { "swift not found on PATH" } else { "cargo not found on PATH" };
            assert_eq!(run.not_available_cause, Some(NotAvailableCause::EngineNotOnPath));
            let RuleOutcome::NotAvailable { rule, engine: got, why } = &run.outcome else { panic!("expected not available: {run:?}") };
            assert_eq!(rule, "layers");
            assert_eq!(*got, engine);
            assert_eq!(why, expected);
        }
        Case::NoManifest => {
            assert_eq!(run.outcome, RuleOutcome::Findings(vec![]));
            assert_eq!(run.no_files.as_deref(), Some("no file its engine checks"));
            assert_eq!(no_files, vec![NoFileRule { rule: "layers".into(), engine: Engine::CargoMetadata, why: "no file its engine checks".into() }]);
        }
    }
}

macro_rules! cases {
    ($( $name:ident => $case:ident ),+ $(,)?) => {
        $(#[test] fn $name() { check_case(stringify!($name), Case::$case); })+
    };
}

cases! {
    cargo_lower_depends_on_higher => CargoLayers,
    swift_lower_depends_on_higher => SwiftLayers,
    cargo_lower_depends_on_higher_through_a_link => CargoLayersNoncanonical,
    swift_lower_depends_on_higher_through_a_link => SwiftLayersNoncanonical,
    cargo_dependency_through_a_link_is_placed_by_its_real_folder => CargoDependencyLink,
    swift_dependency_through_a_link_is_placed_by_its_real_folder => SwiftDependencyLink,
    cargo_absent_is_not_available => CargoAbsent,
    swift_absent_is_not_available => SwiftAbsent,
    no_manifest_precedes_missing_tool => NoManifest,
}
