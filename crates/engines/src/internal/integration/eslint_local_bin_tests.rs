// codechi:test zit
//! ZIT for local ESLint lookup: program_for through availability (`availability_in`, which probes the local
//! stand-in's version, and `availability_from` with PATH given), version probe and run.

use crate::availability_from::availability_from;
use crate::types::Availability;
use rules::Engine;
use std::fs;
use std::path::PathBuf;

/// The `.bin` file a local eslint is: npm's `eslint.cmd` on Windows, where PATHEXT names what runs.
const ESLINT_BIN: &str = if cfg!(windows) { "eslint.cmd" } else { "eslint" };

// Unix only: git_support is used by the test that symlinks the eslint found on PATH; Windows makes a symlink only
// with a privilege.
#[cfg(unix)]
#[path = "../../../tests/support/git.rs"]
mod git_support;
#[cfg(unix)]
#[path = "../../../tests/support/read_rule_file.rs"]
mod read_rule_file;

struct TempFolder(PathBuf);

impl TempFolder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("engines-zit-{}-eslint-{name}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(fs::canonicalize(path).unwrap())
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

#[test]
fn availability_in_finds_local_eslint() {
    let folder = TempFolder::new("availability");
    let root = &folder.0;
    fs::create_dir_all(root.join("node_modules/.bin")).unwrap();
    let eslint = root.join("node_modules/.bin").join(ESLINT_BIN);
    // A stand-in that prints a tested version for `--version`, which `availability_in` probes.
    let stand_in: &[u8] = if cfg!(windows) { b"@echo v10.15.0\r\n" } else { b"#!/bin/sh\necho v10.15.0\n" };
    fs::write(&eslint, stand_in).unwrap();
    // Unix only: it sets the exec bit; Windows has no exec bit, and runs the `.cmd` by its extension.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&eslint, fs::Permissions::from_mode(0o755)).unwrap();
    }
    // The public call, with the real PATH: it can tell the local program from PATH's only where eslint is not on PATH.
    // The proof of its folder wiring comes with cli's change that passes the rule file's folder, whose integration
    // test runs cctao as a child with a PATH holding node but no eslint.
    assert_eq!(crate::availability_in::availability_in(Engine::Eslint, root), Availability::Available);
    // The PATH lookup in `availability_in`'s body (`availability_from`) with PATH given, saying no eslint, so the folder
    // alone decides.
    let on_path = |n: &str| n != "eslint" && procio::which(n).is_some();
    assert_eq!(availability_from(Engine::Eslint, Some(root), on_path), Availability::Available);
    let directory_case = TempFolder::new("availability-dir");
    fs::create_dir_all(directory_case.0.join("node_modules/.bin").join(ESLINT_BIN)).unwrap();
    assert_eq!(
        availability_from(Engine::Eslint, Some(&directory_case.0), on_path),
        Availability::NotAvailable { why: "eslint not found on PATH".into() }
    );
}

// Unix only: it symlinks the eslint found on PATH, with its eslint and typescript-eslint packages, into the folder,
// and Windows makes a symlink only with a privilege.
#[cfg(unix)]
#[test]
fn local_eslint_runs_rule_and_supplies_version() {
    use crate::host::Host;
    use crate::run_rules_versioned_with::run_rules_versioned_with;
    use procio::Cmd;
    use rules::{RelPath, RuleOutcome};
    use std::cell::{Cell, RefCell};
    use std::ffi::OsString;
    use std::os::unix::fs::symlink;
    use std::path::Path;
    let folder = TempFolder::new("local-bin");
    let root = &folder.0;
    git_support::git(root, &["init", "-q"], b"");
    fs::create_dir_all(root.join("node_modules/.bin")).unwrap();
    // eslint's bin on PATH is followed to its package, because `npm root -g` can name another npm's folder than the
    // one eslint was installed in (macOS CI: setup-node's npm first on PATH, eslint under Homebrew).
    let eslint_js = fs::canonicalize(procio::which("eslint").expect("eslint must be on PATH")).unwrap();
    // The canonical bin is <modules>/eslint/bin/eslint.js: ancestors() 0 is eslint.js, 1 bin, 2 eslint, and 3 the
    // modules folder that holds the eslint package.
    let modules = eslint_js.ancestors().nth(3).unwrap().to_path_buf();
    assert!(modules.join("eslint/package.json").is_file(), "no eslint package above {}", eslint_js.display());
    symlink(&eslint_js, root.join("node_modules/.bin/eslint")).unwrap();
    symlink(modules.join("eslint"), root.join("node_modules/eslint")).unwrap();
    symlink(modules.join("typescript-eslint"), root.join("node_modules/typescript-eslint")).unwrap();
    fs::write(root.join("eslint.config.mjs"), "export default [];\n").unwrap();
    fs::write(root.join("example.js"), "var x = 1;\nconsole.log(x);\n").unwrap();
    git_support::git(root, &["add", "example.js"], b"");
    fs::write(root.join("tao.toml"), r#"version = 1
[[rule]]
id = "eslint-test"
engine = "eslint"
check = "no-var"
fix = "Use the recommended form."
"#).unwrap();
    let file = read_rule_file::read_rule_file(&root.join("tao.toml")).unwrap();
    let programs = RefCell::new(Vec::<OsString>::new());
    let run = |cmd: &Cmd| {
        programs.borrow_mut().push(cmd.program.clone());
        procio::run(cmd)
    };
    let on_path = |n: &str| n != "eslint" && procio::which(n).is_some();
    let host = Host { run: &run, on_path: &on_path, raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[] };
    let got = run_rules_versioned_with(&file, root, &[], &host, crate::engine_version::engine_version);

    assert_eq!(got.runs.len(), 1, "{:?}", got.runs);
    let RuleOutcome::Findings(findings) = &got.runs[0].outcome else {
        panic!("expected findings, got {:?}", got.runs[0].outcome);
    };
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].path, RelPath::new("example.js"));
    assert_eq!(got.engines.len(), 1, "{:?}", got.engines);
    assert_eq!(got.engines[0].engine, Engine::Eslint);
    let package: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(modules.join("eslint/package.json")).unwrap()).unwrap();
    assert_eq!(got.engines[0].version.as_deref(), Some(package["version"].as_str().unwrap()),"{:?}", got.engines);
    let programs = programs.borrow();
    let eslint: Vec<_> = programs.iter().filter(|p| Path::new(p).file_name().is_none_or(|n| n != "git")).collect();
    assert!(eslint.len() >= 2, "{eslint:?}");
    assert!(eslint.iter().all(|p| Path::new(p) == root.join("node_modules/.bin/eslint")), "{eslint:?}");
}
