//! `approval_check_at`: the approval check of a change against a base, read from git.

use super::base_error::BaseError;
use super::base_rule_file_from_bytes::base_rule_file_from_bytes;
use super::commit_reads::CommitReads;
use super::exception_verdict::exception_verdict;
use super::read_history::read_history;
use crate::UsageError;
use ccvcslib::VcsError;
use report::{ApprovalCheck, Oid};
use rules::RuleFile;
use std::path::Path;

/// The approval check of the rule file at `path` (`now` as read there) against commit `base`, the `--base` given as
/// `rev` (SPEC-rules WO-rules-10). The base's rule file is read at `base` by its file name in its folder (an empty
/// parent is ".") and its bytes are read and checked as `cctao rules --loosened` reads them
/// (`base_rule_file_from_bytes`): not UTF-8 it is a usage error, and its problems come labelled `<path> (at <rev>)`.
/// A file missing at `base` is an empty rule file here, with no `[approvals]` and no exception, where `--loosened`
/// refuses it. A file name that is not UTF-8 or starts with `-` is a usage error before git is asked. With no
/// governing `[approvals]` (`rules::governing_approvals`) nothing is checked and git is asked nothing more. Else each
/// exception the change brings (`rules::brought_exceptions`), in now's order, is checked against the commits from
/// `base` to HEAD with `exception_verdict`; each one not verified is an `unverified` entry with its why. Any git error
/// is a usage error naming `rev` and git's words; HEAD naming no commit is one naming `rev` and `HEAD names no commit`.
pub(crate) fn approval_check_at(
    reads: &CommitReads,
    rev_parse: &dyn Fn(&Path, &str) -> Result<Option<Oid>, VcsError>,
    path: &Path,
    now: &RuleFile,
    base: &Oid,
    rev: &str,
) -> Result<ApprovalCheck, BaseError> {
    let folder = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    let name = path.file_name().unwrap_or_default();
    let shown = name.to_string_lossy();
    let Some(name) = name.to_str() else {
        return Err(usage(
            format!("rule file name {shown} is not UTF-8"),
            "Rename the rule file to a UTF-8 name, or leave --base out.".to_string(),
        ));
    };
    if name.starts_with('-') {
        return Err(usage(
            format!("rule file name {shown} starts with '-', which cctao cannot read at a --base revision"),
            "Rename the rule file, or leave --base out.".to_string(),
        ));
    }
    let git = |words: &dyn std::fmt::Display| {
        usage(
            format!("git could not check approvals against base '{rev}': {words}"),
            format!("Check that git runs here and that {rev} and HEAD are commits of this repository."),
        )
    };
    let base_rf = match (reads.blob_at)(folder, base, name).map_err(|g| git(&g))? {
        Some(bytes) => base_rule_file_from_bytes(bytes, path, rev, folder, "--base")?,
        None => RuleFile::new(folder.to_path_buf()),
    };
    let Some(by) = rules::governing_approvals(&base_rf, now).map(|a| a.by) else {
        return Ok(ApprovalCheck::default());
    };
    let head = rev_parse(folder, "HEAD").map_err(|g| git(&g))?.ok_or_else(|| git(&"HEAD names no commit"))?;
    let steps = read_history(reads, folder, name, base, &head).map_err(|g| git(&g))?;
    let signature = |id: &Oid| (reads.commit_signature)(folder, id);
    let mut unverified = Vec::new();
    for (exception, _) in rules::brought_exceptions(&base_rf, now) {
        if let (_, Some(why)) = exception_verdict(by, exception, &steps, &signature).map_err(|g| git(&g))? {
            unverified.push((exception.clone(), why));
        }
    }
    Ok(ApprovalCheck { by: Some(by), checked: true, unverified })
}

/// A usage error as a `BaseError`.
fn usage(what: String, fix: String) -> BaseError {
    BaseError::Usage(UsageError { what, fix })
}
