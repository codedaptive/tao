// codechi:test rit
//! Validation (creator #265; S-32, S-33, S-37; SPEC-platforms, Tests; SPEC-cli WO-cli-4): the built binary's
//! `install -y` and `uninstall` in a throwaway home folder (`HOME_VAR`: HOME, USERPROFILE on Windows) that holds a
//! Claude Code folder, with a PATH of the home's .local/bin and the system folders (/usr/bin and /bin on unix,
//! `<SystemRoot>\System32` on Windows). Install places the real file `cctao` (`cctao.exe` on Windows) alone in
//! .local/bin, writes the skill and the record; `cctao --version` run by the bare name `cctao` answers as the built
//! binary does; the placed binary's own `install -y` copies nothing. Uninstall run by the placed file leaves nothing at
//! its path and no record: it removes it, or, when Windows refuses to delete the running file, moves it into the
//! temporary folder. It removes the skill and the folders install made too, and leaves what was there before: the
//! harness folder and another skill in it.

use std::fs;
use std::path::{Path, PathBuf};

use engines::HOME_VAR;

use crate::run_clean::run_clean;

/// The placed file's name (SPEC-platforms, Names and folders).
const PLACED: &str = if cfg!(windows) { "cctao.exe" } else { "cctao" };

/// The throwaway folder; removed when the case ends, pass or fail.
struct Throwaway(PathBuf);

impl Drop for Throwaway {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The child's variables: the home folder's variable, a PATH of the home's .local/bin then the system folders, LANG,
/// and the parent's temporary folder variables (TMPDIR on unix; on Windows TEMP and TMP, with SystemRoot too), so the
/// child's temp_dir is the parent's: they are scratch space, not a user's own files, and when Windows refuses to
/// delete the running binary, uninstall moves it into that folder (SPEC-platforms, Install and uninstall on Windows).
fn vars(home: &Path) -> Vec<(String, String)> {
    let parent = |var: &str| std::env::var(var).ok().map(|value| (var.to_string(), value));
    let system: Vec<PathBuf> = if cfg!(windows) {
        parent("SystemRoot").map(|(_, root)| PathBuf::from(root).join("System32")).into_iter().collect()
    } else {
        vec![PathBuf::from("/usr/bin"), PathBuf::from("/bin")]
    };
    let path = std::env::join_paths(std::iter::once(home.join(".local").join("bin")).chain(system)).unwrap();
    let mut vars = vec![
        (HOME_VAR.to_string(), home.display().to_string()),
        ("PATH".to_string(), path.to_string_lossy().into_owned()),
        ("LANG".to_string(), "C".to_string()),
    ];
    let passed: &[&str] = if cfg!(windows) { &["TEMP", "TMP", "SystemRoot"] } else { &["TMPDIR"] };
    vars.extend(passed.iter().filter_map(|var| parent(var)));
    vars
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).to_string()
}

/// The throwaway root: canonical on unix, where macOS's temporary folder sits behind the link /var; on Windows
/// temp_dir()'s own form, since a canonical `\\?\` path does not belong on PATH.
fn throwaway_root() -> Throwaway {
    let root = std::env::temp_dir().join(format!("cctao-validation-install-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    if cfg!(windows) { Throwaway(root) } else { Throwaway(fs::canonicalize(&root).unwrap()) }
}

#[test]
fn install_y_places_cctao_and_the_skill_and_uninstall_removes_them() {
    let built = env!("CARGO_BIN_EXE_cctao");
    let root = throwaway_root();
    let home = root.0.join("home");
    let other_skill = home.join(".claude").join("skills").join("other").join("SKILL.md");
    fs::create_dir_all(other_skill.parent().unwrap()).unwrap();
    fs::write(&other_skill, "another tool's skill\n").unwrap();
    let bin = home.join(".local").join("bin").join(PLACED);
    let skill = home.join(".claude").join("skills").join("cctao").join("SKILL.md");
    let record = home.join(".local").join("state").join("cctao").join("installed");

    let out = run_clean(built, &["install", "-y"], &root.0, vars(&home));
    let said = format!("stdout: {}\nstderr: {}", text(&out.stdout), text(&out.stderr));
    assert_eq!(out.code, Some(0), "install -y succeeds: {said}");

    let meta = fs::symlink_metadata(&bin).unwrap_or_else(|e| panic!("no {}: {e}\n{said}", bin.display()));
    assert!(meta.is_file(), "the placed binary is a real file, not a link: {said}");
    // Unix exec bit: install sets one on unix; Windows starts a program by its extension.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_ne!(meta.permissions().mode() & 0o111, 0, "cctao is executable");
    }
    assert_eq!(fs::read(&bin).unwrap(), fs::read(built).unwrap(), "the placed file is the built binary");
    let mut names: Vec<_> = fs::read_dir(bin.parent().unwrap()).unwrap().map(|e| e.unwrap().file_name()).collect();
    names.sort();
    assert_eq!(names, [PLACED], "install places {PLACED} alone in .local/bin: {said}");
    let skill_text = fs::read_to_string(&skill).unwrap_or_else(|e| panic!("no {}: {e}\n{said}", skill.display()));
    assert!(skill_text.starts_with("---\nname: cctao\n"), "the skill names cctao: {skill_text}");
    assert!(skill_text.contains("`cctao check"), "the skill tells the agent to run cctao check");
    assert!(record.is_file(), "install writes its record at {}: {said}", record.display());

    let want = run_clean(built, &["--version"], &root.0, vars(&home));
    let got = run_clean("cctao", &["--version"], &root.0, vars(&home));
    assert_eq!(got.code, Some(0), "cctao --version by name: {}", text(&got.stderr));
    assert!(text(&got.stdout).starts_with("cctao "), "the version names cctao: {}", text(&got.stdout));
    assert_eq!(text(&got.stdout), text(&want.stdout), "cctao by name answers as the built binary");

    let again = run_clean(bin.clone(), &["install", "-y"], &root.0, vars(&home));
    let said = format!("stdout: {}\nstderr: {}", text(&again.stdout), text(&again.stderr));
    assert_eq!(again.code, Some(0), "the placed cctao's install -y succeeds: {said}");
    assert!(!text(&again.stdout).lines().any(|line| line.starts_with("placed ")), "it copies nothing: {said}");
    assert_eq!(fs::read(&bin).unwrap(), fs::read(built).unwrap(), "the placed file is still the built binary");

    let gone = run_clean(bin.clone(), &["uninstall"], &root.0, vars(&home));
    let said = format!("stdout: {}\nstderr: {}", text(&gone.stdout), text(&gone.stderr));
    if let Some(moved) = moved_to(&text(&gone.stdout), &bin) {
        let _ = fs::remove_file(&moved);
    }
    assert_eq!(gone.code, Some(0), "uninstall succeeds: {said}");
    removal_said(&text(&gone.stdout), &bin, &said);
    for placed in [&bin, &skill, &record] {
        let err = fs::symlink_metadata(placed).expect_err(&format!("uninstall removed {}: {said}", placed.display()));
        assert_eq!(err.kind(), std::io::ErrorKind::NotFound, "{} is gone: {err}", placed.display());
    }
    let left = everything_under(&home);
    let want_left: Vec<PathBuf> = [
        home.join(".claude"),
        home.join(".claude").join("skills"),
        home.join(".claude").join("skills").join("other"),
        other_skill.clone(),
    ]
    .into();
    assert_eq!(left, want_left, "uninstall leaves only what was there before install: {said}");
    assert_eq!(fs::read_to_string(&other_skill).unwrap(), "another tool's skill\n", "the other skill is untouched");
}

/// The line uninstall run by the placed file says about it: `removed <bin>` on unix; on Windows `moved <bin> to
/// <temporary file>: ...`, the file in the temporary folder named `cctao-uninstalled-<pid>-<n>.exe`.
fn removal_said(stdout: &str, bin: &Path, said: &str) {
    if cfg!(windows) {
        let moved = moved_to(stdout, bin).unwrap_or_else(|| panic!("a moved line for {}: {said}", bin.display()));
        assert_eq!(moved.parent(), Some(std::env::temp_dir().as_path()), "moved into the temporary folder: {said}");
        let name = moved.file_name().unwrap().to_string_lossy().into_owned();
        let numbers = name.strip_prefix("cctao-uninstalled-").and_then(|rest| rest.strip_suffix(".exe"));
        let fits = numbers.and_then(|n| n.split_once('-')).is_some_and(|(pid, n)| {
            [pid, n].iter().all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
        });
        assert!(fits, "the temporary file is cctao-uninstalled-<pid>-<n>.exe: {name}\n{said}");
    } else {
        let removed = format!("removed {}", bin.display());
        assert!(stdout.lines().any(|line| line == removed), "uninstall says {removed}: {said}");
    }
}

/// The temporary file of the line `moved <bin> to <temporary file>: Windows does not delete a running program;
/// delete it once this run ends`, when stdout holds one.
fn moved_to(stdout: &str, bin: &Path) -> Option<PathBuf> {
    let head = format!("moved {} to ", bin.display());
    let tail = ": Windows does not delete a running program; delete it once this run ends";
    stdout.lines().find_map(|line| line.strip_prefix(&head)?.strip_suffix(tail).map(PathBuf::from))
}

/// Every path under `dir`, links not followed, sorted.
fn everything_under(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        found.push(path.clone());
        if fs::symlink_metadata(&path).unwrap().is_dir() {
            found.extend(everything_under(&path));
        }
    }
    found.sort();
    found
}
