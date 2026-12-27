use crate::EnginePorts;
use crate::base_copy_guard::BaseCopyGuard;
use crate::base_only::base_only;
use crate::failed::failed;
use crate::git_stop::git_stop;
use crate::listing_failed::listing_failed;
use crate::make_base_copy::make_base_copy;
use crate::repo_top::repo_top;
use crate::joined_unless_rooted::joined_unless_rooted;
use crate::rule_folder::rule_folder;
use crate::run_in_copy::run_in_copy;
use crate::stopped::stopped;
use crate::types::{CheckedRules, Stop};
use crate::unrun::unrun;
use ports::Oid;
use rules::{RelPath, RuleFile};
use std::io::Write;
use std::path::{Path, PathBuf};

pub(crate) fn base_checked(
    picked: &RuleFile,
    repo: &Path,
    only: &[RelPath],
    base: &str,
    ports: EnginePorts<'_>,
    err: &mut dyn Write,
) -> CheckedRules {
    if picked.rules.is_empty() {
        return CheckedRules { runs: Vec::new(), engines: Vec::new() };
    }
    let (top, rel, revision, only) = match base_place(picked, repo, only, base, ports) {
        Ok(place) => place,
        Err(stop) => return unrun(picked, &|rule| stopped(rule, listing_failed(rule, &stop), &[])),
    };
    let mut guard = BaseCopyGuard::new(ports.files, err);
    match make_base_copy(&top, &revision, &mut guard, ports) {
        Ok(copy) => run_in_copy(picked, &copy, &rel, &only, &revision.0, &top, &mut guard.links, ports),
        Err(stop) => unrun(picked, &|rule| stopped(rule, stop.clone(), &[])),
    }
}

fn base_place(
    picked: &RuleFile,
    repo: &Path,
    only: &[RelPath],
    base: &str,
    ports: EnginePorts<'_>,
) -> Result<(PathBuf, PathBuf, Oid, Vec<RelPath>), Stop> {
    let unresolved =
        |path: &Path, err: ports::FileError| failed(format!("cannot resolve the folder {}: {err}", path.display()));
    let folder = rule_folder(picked, repo, ports.files)
        .map_err(|err| unresolved(&joined_unless_rooted(repo, &picked.folder.to_string_lossy()), err))?;
    let relative = |root: &Path| {
        folder.strip_prefix(root)
            .map_err(|_| failed(format!("the rule file's folder {} is not in the repository", folder.display())))
    };
    relative(&ports.files.resolve_dir(repo).map_err(|err| unresolved(repo, err))?)?;
    let top = repo_top(&folder, ports)?;
    let rel = relative(&top)?.to_path_buf();
    let revision = ports.repo
        .resolve_revision(&top, base)
        .map_err(|err| git_stop(err, ports))?
        .ok_or_else(|| failed(format!("{base}: not a revision in this repository")))?;
    let only = base_only(&folder, &revision, only, ports)?;
    Ok((top, rel, revision, only))
}
