//! `base_checked`: a rule file's rules run on a working copy of a base commit, the copy removed after. It runs git
//! and engines and writes the real filesystem, so it has no unit-test sibling: its proof is the zone integration
//! tests in tests/base_run.rs.

use crate::base_only::base_only;
use crate::failed::failed;
use crate::git_stop::git_stop;
use crate::make_base_copy::make_base_copy;
use crate::remove_base_copy::remove_base_copy;
use crate::repo_top::repo_top;
use crate::rule_folder::rule_folder;
use crate::run_in_copy::run_in_copy;
use crate::stopped::stopped;
use crate::types::{CheckedRules, Stop};
use crate::unrun::unrun;
use ccvcslib::{GitVcs, Revision, Vcs};
use rules::{RelPath, RuleFile};
use std::path::{Path, PathBuf};

/// Every rule of `picked` run on the base commit `base` names (`run_in_copy`), in a working copy of it made from the
/// top of `repo`'s repository (`make_base_copy`), with `only` widened by the renames since the base (`base_only`).
/// With no rule, nothing is made and the check is empty. A stop before the run (a rule file folder that cannot be
/// resolved or lies outside `repo`, a git error, a `base` that names no revision, a copy that cannot be made, a head
/// entry that cannot be linked, copied or rewritten into it) makes every rule
/// that outcome (`stopped`, so a cctao failure is `Failed` with no exit code). Whatever the run came to,
/// the copy and its links are removed (`remove_base_copy`) when this call made its folder; a folder already at the
/// copy's path is never removed.
pub(crate) fn base_checked(picked: &RuleFile, repo: &Path, only: &[RelPath], base: &str) -> CheckedRules {
    if picked.rules.is_empty() {
        return CheckedRules { runs: Vec::new(), engines: Vec::new() };
    }
    let (top, rel, revision, only) = match base_place(picked, repo, only, base) {
        Ok(place) => place,
        Err(stop) => return unrun(picked, &|rule| stopped(rule, stop.clone(), &[])),
    };
    let mut links: Vec<PathBuf> = Vec::new();
    let (copy, checked) = match make_base_copy(&top, &revision) {
        Ok(copy) => {
            let checked = run_in_copy(picked, &copy, &rel, &only, &revision.0, &top, &mut links);
            (Some(copy), checked)
        }
        Err((copy, stop)) => (copy, unrun(picked, &|rule| stopped(rule, stop.clone(), &[]))),
    };
    if let Some(copy) = copy.filter(|copy| std::fs::symlink_metadata(copy).is_ok()) {
        remove_base_copy(&copy, &links);
    }
    checked
}

/// The head's repository top (canonical), the rule file's folder relative to it, the base's revision and the base
/// run's `only`. A rule file folder outside `repo` is `Failed` with no exit code, naming the folder; a `base` that
/// names no revision is `Failed` with no exit code, `<base>: not a revision in this repository`.
fn base_place(
    picked: &RuleFile,
    repo: &Path,
    only: &[RelPath],
    base: &str,
) -> Result<(PathBuf, PathBuf, Revision, Vec<RelPath>), Stop> {
    let unresolved = |path: &Path, err: std::io::Error| failed(format!("cannot resolve the folder {}: {err}", path.display()));
    let folder = rule_folder(picked, repo).map_err(|err| unresolved(&repo.join(&picked.folder), err))?;
    if !folder.starts_with(std::fs::canonicalize(repo).map_err(|err| unresolved(repo, err))?) {
        return Err(failed(format!("the rule file's folder {} is not in the repository", folder.display())));
    }
    let top = repo_top(&folder)?;
    let rel = folder
        .strip_prefix(&top)
        .map_err(|_| failed(format!("the rule file's folder {} is not in the repository", folder.display())))?
        .to_path_buf();
    let revision = GitVcs::default()
        .resolve_revision(&top, base)
        .map_err(|err| git_stop(err, procio::which))?
        .ok_or_else(|| failed(format!("{base}: not a revision in this repository")))?;
    let only = base_only(&folder, &revision, only)?;
    Ok((top, rel, revision, only))
}
