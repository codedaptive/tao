use super::real_ports::real_ports;
use super::BaselineWorld;
use ccvcslib::{GitEnvPolicy, GitVcs, Vcs};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::LazyLock;

/// Every set built into cctao with its ready mark, from `rules::baseline_sets`: read once, as `default_sets` borrows it
/// for the whole process.
static SETS: LazyLock<Vec<(String, bool)>> = LazyLock::new(rules::baseline_sets);

/// The next case folder number: shared by the whole process, so no two cases of one run get the same folder name,
/// even after the first folder is removed.
static NEXT: AtomicU64 = AtomicU64::new(0);

impl BaselineWorld<'static> {
    pub fn real() -> BaselineWorld<'static> {
        let ports = real_ports();
        BaselineWorld {
            repo: ports.repo,
            files: ports.files,
            default_sets: &SETS,
            rules_of: &rules::baseline_rules,
            make_folder: &make_folder,
            write_file: &write_file,
            commit_all: &commit_all,
            remove_folder: &|folder| fs::remove_dir_all(folder),
            run_rules: Box::leak(Box::new(move |file: &rules::RuleFile, repo: &Path, only: &[rules::RelPath], base: Option<&str>| {
                engines::run_rules_versioned_at(file, repo, only, base, ports)
            })),
        }
    }
}

/// A new empty folder `cctao-baseline-<pid>-<n>` under the system temp folder, `n` the process's next number (the one
/// after when that name is already there), made a git repository with `git init -q` through ccvcslib's
/// `make_repository`, no hook run (it passes `core.hooksPath=/dev/null`, `NUL` on Windows): an engine that cctao hands
/// its files (ShellCheck) lists them with git. A git that cannot run or fails is an error naming the step
/// ("git init: ..."), the folder removed first.
fn make_folder() -> io::Result<PathBuf> {
    let folder = loop {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let folder = std::env::temp_dir().join(format!("cctao-baseline-{}-{n}", std::process::id()));
        match fs::create_dir(&folder) {
            Ok(()) => break folder,
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    };
    VCS.make_repository(&folder).map_err(|e| io::Error::other(format!("git init: {e}"))).inspect_err(|_| {
        let _ = fs::remove_dir_all(&folder);
    })?;
    Ok(folder)
}

/// Stages every file in `folder` through ccvcslib's `stage_all` (no hook runs; `core.autocrlf=false`, so line
/// endings are staged as written; `VCS`'s Lifecycle policy, so no inherited variable such as `GIT_DIR` points it at
/// another repository) and commits it as `base` through its `commit_index`: cctao's own name, no signing so no user
/// setting is needed, no hook, and an empty commit when there is nothing to commit. The new commit's id.
fn commit_all(folder: &Path) -> io::Result<String> {
    VCS.stage_all(folder).map_err(|e| io::Error::other(format!("git add: {e}")))?;
    VCS.commit_index(folder, "cctao", "cctao@localhost", "base")
        .map(|revision| revision.0)
        .map_err(|e| io::Error::other(format!("git commit: {e}")))
}

/// The git every case folder is made, staged and committed with, under the environment policy the rest of cctao
/// uses.
const VCS: GitVcs = GitVcs { policy: GitEnvPolicy::Lifecycle };

/// Writes `text` at `path`, making its parent folders first. The path comes from `case_path`, which keeps it inside
/// the case folder.
fn write_file(path: &Path, text: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, text)
}
