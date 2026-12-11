//! `loosened_entries`: each loosening since the base, with who made it and its approval, read from git.
//!
//! No sibling unit test: it is git and disk wiring over the pickers and listers it names, covered by
//! `run_loosened_tests.rs` and the ZITs `tests/world/approvals_real.rs` and `tests/world/rules_loosened_real.rs`.

use super::commit_reads::CommitReads;
use super::commit_step::CommitStep;
use super::exception_pick::exception_pick;
use super::exception_verdict::exception_verdict;
use super::file_bytes_at_pick::file_bytes_at_pick;
use super::file_bytes_loosenings::file_bytes_loosenings;
use super::folder_relative::folder_relative;
use super::read_history::read_history;
use super::ruff_settings_bytes::ruff_settings_bytes;
use super::ruff_settings_loosenings::ruff_settings_loosenings;
use super::rule_file_pick::rule_file_pick;
use super::who_of::who_of;
use super::RulesWorld;
use crate::{LooseningEntry, UsageError};
use ccvcslib::VcsError;
use report::Oid;
use rules::{ApprovalsBy, Engine, RuleFile};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// A file's bytes as git reads them at one commit; None when the commit holds no such path.
type Bytes = Result<Option<Vec<u8>>, VcsError>;

/// What `now`, the rule file at `path`, loosened since `base` as committed at `base_oid`, the commit the `--base`
/// revision `rev` names (SPEC-baseline, "What a change loosened"), git and the disk read through `world`:
/// `rules::loosened`'s list, the files a rule names whose bytes changed (`file_bytes_loosenings`), then the project's
/// ruff settings changed, once per ruff rule (`ruff_settings_loosenings`, read at the top `world.toplevel` gives,
/// asked only when `now` has a ruff rule), each with the commit that made it among those from `base_oid` to HEAD, or
/// why none is named (`who_of`). An exception the change brings is picked by `exception_pick`, under a governing
/// `[approvals]` with `verified` or `not verified: <why>` (`exception_verdict`); a file's change by
/// `file_bytes_at_pick` (over the bytes `ruff_settings_bytes` counts, for the project's ruff settings); any other by
/// `rule_file_pick`. git is asked in the rule file's folder (an empty parent is "."; the top for the project's ruff
/// settings), each file once per commit, at the path it was read as, a rooted one as `folder_relative` makes it from
/// the canonical top. Err is a usage error: `file_bytes_loosenings`' own, else "git could not read the commits since
/// base '<rev>'" with `HEAD names no commit` or git's words.
pub(crate) fn loosened_entries(
    world: &RulesWorld,
    path: &Path,
    (base_oid, rev): (&Oid, &str),
    (base, now): (&RuleFile, &RuleFile),
) -> Result<Vec<LooseningEntry>, UsageError> {
    let reads = CommitReads {
        commits_between: world.commits_between,
        commit_details: world.commit_details,
        commit_signature: world.commit_signature,
        blob_at: world.blob_at,
    };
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
    let head = (world.rev_parse)(folder, "HEAD").map_err(|g| git(&g))?.ok_or_else(|| git(&"HEAD names no commit"))?;
    let steps = read_history(&reads, folder, &name, base_oid, &head).map_err(|g| git(&g))?;
    let by = rules::governing_approvals(base, now).map(|a| a.by);
    let signature = |id: &Oid| (reads.commit_signature)(folder, id);
    let mut entries = rule_file_entries(base, now, &steps, by, &signature).map_err(|g| git(&g))?;
    let blobs = RefCell::new(HashMap::new());
    let blob_in = |at: &Path, oid: &Oid, file: &str| -> Bytes {
        let key = (at.to_path_buf(), oid.clone(), file.to_string());
        if let Some(bytes) = blobs.borrow().get(&key) {
            return Ok(Option::clone(bytes));
        }
        let bytes = (reads.blob_at)(at, oid, file)?;
        blobs.borrow_mut().insert(key, bytes.clone());
        Ok(bytes)
    };
    let at_now = |file: &str| (world.now_bytes)(&folder.join(file));
    let inside = |file: &str| -> Result<Option<String>, VcsError> {
        let top = (world.toplevel)(folder)?;
        Ok(folder_relative(&canonical_near(&top), &canonical_near(folder), &canonical_near(Path::new(file))))
    };
    let named = file_bytes_loosenings(base, now, &|file| blob_in(folder, base_oid, file), &at_now, &inside)?;
    for (loosening, file) in &named {
        let pick = file_bytes_at_pick(&steps, base_oid, &|oid| blob_in(folder, oid, file)).map_err(|g| git(&g))?;
        let (who, why) = who_of(pick, &steps);
        entries.push(LooseningEntry { loosening: loosening.clone(), who, why, approval: None });
    }
    if now.rules.iter().any(|rule| rule.engine == Engine::Ruff) {
        let top = (world.toplevel)(folder).map_err(|g| git(&g))?;
        let real_top = canonical_near(&top);
        let at = folder_relative(&real_top, &real_top, &canonical_near(folder)).unwrap_or_else(|| ".".to_string());
        let at_now = |file: &str| (world.now_bytes)(&top.join(file));
        let found = ruff_settings_loosenings(base, now, &at, &|file| blob_in(&top, base_oid, file), &at_now, &named);
        for (loosening, file) in found.map_err(|g| git(&g))? {
            let counted = |oid: &Oid| Ok(ruff_settings_bytes(&file, blob_in(&top, oid, &file)?));
            let (who, why) = who_of(file_bytes_at_pick(&steps, base_oid, &counted).map_err(|g| git(&g))?, &steps);
            entries.push(LooseningEntry { loosening, who, why, approval: None });
        }
    }
    Ok(entries)
}

/// `path` canonicalized, or its nearest ancestor that canonicalizes with the rest of `path` joined back on (a file
/// gone from the working tree still resolves), or `path` itself when none does.
fn canonical_near(path: &Path) -> PathBuf {
    path.ancestors()
        .find_map(|near| {
            let rest = path.strip_prefix(near).ok()?;
            std::fs::canonicalize(near).ok().map(|real| real.join(rest))
        })
        .unwrap_or_else(|| path.to_path_buf())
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
