//! `loosened_entries`: each loosening since the base, with who made it and its approval, read from git.
//!
//! No sibling unit test: it is git wiring over `exception_verdict`, `exception_pick`, `rule_file_pick`,
//! `file_bytes_loosenings`, `file_bytes_pick` and `who_of`, covered by the ZIT `tests/world/approvals_real.rs`.

use super::commit_reads::CommitReads;
use super::commit_step::CommitStep;
use super::exception_pick::exception_pick;
use super::exception_verdict::exception_verdict;
use super::file_bytes_loosenings::file_bytes_loosenings;
use super::file_bytes_pick::file_bytes_pick;
use super::read_history::read_history;
use super::rule_file_pick::rule_file_pick;
use super::who_of::who_of;
use crate::{LooseningEntry, UsageError};
use ccvcslib::VcsError;
use report::Oid;
use rules::{ApprovalsBy, RuleFile};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;

/// What `now`, the rule file at `path`, loosened since `base` as committed at `base_oid` (SPEC-baseline, "What a
/// change loosened"): `rules::loosened`'s list, then the files whose bytes changed (`file_bytes_loosenings`, now's
/// read with `now_bytes`), each with the commit that made it among those from `base_oid` to HEAD, or why none is
/// named (`who_of`). An exception the change brings (`rules::brought_exceptions`) is picked by `exception_pick`, and
/// under a governing `[approvals]` (`rules::governing_approvals`) also carries `verified` or `not verified: <why>`
/// (`exception_verdict`); a file's change by `file_bytes_pick`; every other loosening by `rule_file_pick`. git is
/// asked in the rule file's folder (an empty parent is "."), each file once per commit. Err is a usage error:
/// `file_bytes_loosenings`' own for a file a rule names that git cannot read at the base, else "git could not read
/// the commits since base '<rev>'" with `HEAD names no commit` or git's words.
#[allow(clippy::too_many_arguments)] // git's three reads, the rule file and its base, and the two sides compared
pub(crate) fn loosened_entries(
    reads: &CommitReads,
    rev_parse: &dyn Fn(&Path, &str) -> Result<Option<Oid>, VcsError>,
    now_bytes: &dyn Fn(&Path) -> Option<Vec<u8>>,
    path: &Path,
    base_oid: &Oid,
    rev: &str,
    base: &RuleFile,
    now: &RuleFile,
) -> Result<Vec<LooseningEntry>, UsageError> {
    let folder = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    // read_base_rule_file has already refused a name that is not UTF-8.
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let git = |g: &dyn std::fmt::Display| UsageError {
        what: format!("git could not read the commits since base '{rev}': {g}"),
        fix: "Run cctao rules inside a git repository to use --base.".to_string(),
    };
    let head = rev_parse(folder, "HEAD").map_err(|g| git(&g))?.ok_or_else(|| git(&"HEAD names no commit"))?;
    let steps = read_history(reads, folder, &name, base_oid, &head).map_err(|g| git(&g))?;
    let by = rules::governing_approvals(base, now).map(|a| a.by);
    let signature = |id: &Oid| (reads.commit_signature)(folder, id);
    let mut entries = rule_file_entries(base, now, &steps, by, &signature).map_err(|g| git(&g))?;
    let blobs = RefCell::new(HashMap::new());
    let blob = |oid: &Oid, file: &str| -> Result<Option<Vec<u8>>, VcsError> {
        let key = (oid.clone(), file.to_string());
        if let Some(bytes) = blobs.borrow().get(&key) {
            return Ok(Option::clone(bytes));
        }
        let bytes = (reads.blob_at)(folder, oid, file)?;
        blobs.borrow_mut().insert(key, bytes.clone());
        Ok(bytes)
    };
    let at_now = |file: &str| now_bytes(&folder.join(file));
    for loosening in file_bytes_loosenings(base, now, &|file| blob(base_oid, file), &at_now)? {
        let file = loosening.after.clone().unwrap_or_default();
        let bytes = steps
            .iter()
            .map(|step| {
                let parent = |p: &Oid| blob(p, &file);
                Ok((blob(&step.id, &file)?, step.parent.as_ref().map(parent).transpose()?.flatten()))
            })
            .collect::<Result<Vec<_>, VcsError>>()
            .map_err(|g| git(&g))?;
        let base_bytes = blob(base_oid, &file).map_err(|g| git(&g))?;
        let (who, why) = who_of(file_bytes_pick(&steps, &base_bytes, &bytes), &steps);
        entries.push(LooseningEntry { loosening, who, why, approval: None });
    }
    Ok(entries)
}

/// One entry for each of `rules::loosened(base, now)`, in its order. Walking it with a cursor into the exceptions the
/// change brings, an element equal to the next one's loosening is that exception's entry.
fn rule_file_entries(
    base: &RuleFile,
    now: &RuleFile,
    steps: &[CommitStep],
    by: Option<ApprovalsBy>,
    signature: &dyn Fn(&Oid) -> Result<ccvcslib::CommitSignature, VcsError>,
) -> Result<Vec<LooseningEntry>, VcsError> {
    let brought = rules::brought_exceptions(base, now);
    let mut next = brought.iter().peekable();
    let mut entries = Vec::new();
    for loosening in rules::loosened(base, now) {
        let (pick, approval) = match next.next_if(|(_, brought)| *brought == loosening) {
            Some((exception, _)) => match by {
                Some(by) => {
                    let (pick, why) = exception_verdict(by, exception, steps, signature)?;
                    (pick, Some(why.map_or_else(|| "verified".to_string(), |why| format!("not verified: {why}"))))
                }
                None => (exception_pick(exception, steps), None),
            },
            None => (rule_file_pick(base, &loosening, steps), None),
        };
        let (who, why) = who_of(pick, steps);
        entries.push(LooseningEntry { loosening, who, why, approval });
    }
    Ok(entries)
}
