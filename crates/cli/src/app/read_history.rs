//! `read_history`: the commits of a change, each with the rule file at it and at its only parent.
//!
//! No sibling unit test: it is git wiring, covered by the zone integration test `tests/world/approvals_real.rs`.

use super::commit_reads::CommitReads;
use super::commit_step::CommitStep;
use super::oid_of_revision::oid_of_revision;
use ccvcslib::VcsError;
use report::Oid;
use rules::RuleFile;
use std::collections::HashMap;
use std::path::Path;

/// The commits `head` reaches and `base` does not, oldest first, each with its author's email and its author as
/// `Name <email>` (both as stored), whether it is a merge, its only parent, and the rule file `name` (relative to
/// `folder`) at it and at that parent; a rule file missing, not UTF-8 or not parsing is None. Each commit's rule file is read once: a parent is usually the step before. Every git error is
/// returned.
pub(crate) fn read_history(
    reads: &CommitReads,
    folder: &Path,
    name: &str,
    base: &Oid,
    head: &Oid,
) -> Result<Vec<CommitStep>, VcsError> {
    let mut files: HashMap<Oid, Option<RuleFile>> = HashMap::new();
    let mut file_at = |oid: &Oid| -> Result<Option<RuleFile>, VcsError> {
        if let Some(file) = files.get(oid) {
            return Ok(file.clone());
        }
        let file = (reads.blob_at)(folder, oid, name)?
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .and_then(|text| RuleFile::parse(&text, folder).ok());
        files.insert(oid.clone(), file.clone());
        Ok(file)
    };
    let mut steps = Vec::new();
    for id in (reads.commits_between)(folder, base, head)? {
        let details = (reads.commit_details)(folder, &id)?;
        let merge = details.parents.len() > 1;
        let parent = match details.parents.as_slice() {
            [only] => oid_of_revision(Some(only.clone()))?,
            _ => None,
        };
        let parent_file = match &parent {
            Some(parent) => file_at(parent)?,
            None => None,
        };
        let file = file_at(&id)?;
        let author = format!("{} <{}>", details.author.name, details.author.email);
        steps.push(CommitStep { id, email: details.author.email, author, merge, parent, file, parent_file });
    }
    Ok(steps)
}
