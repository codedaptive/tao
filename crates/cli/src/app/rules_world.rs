use ccvcslib::{CommitDetails, CommitSignature, VcsError};
use report::Oid;
use rules::{Problem, RuleFile};
use std::path::{Path, PathBuf};

pub struct RulesWorld<'a> {
    /// The top of the repository holding a folder.
    pub toplevel: &'a dyn Fn(&Path) -> Result<PathBuf, VcsError>,
    /// Whether a rule file is there.
    pub exists: &'a dyn Fn(&Path) -> bool,
    /// The rule file read and checked, or its problems.
    pub read: &'a dyn Fn(&Path) -> Result<RuleFile, Vec<Problem>>,
    pub availability: &'a dyn Fn(&rules::Rule, &Path) -> engines::Availability,
    pub installed: &'a dyn Fn(rules::Engine, &Path) -> engines::Availability,
    pub version: &'a dyn Fn(rules::Engine, &Path) -> Option<String>,
    /// Whole seconds since the Unix epoch; the UTC day holding it decides which exceptions have expired.
    pub now: &'a dyn Fn() -> u64,
    /// The commit a revision names in the repository holding a folder; None when it names none.
    pub rev_parse: &'a dyn Fn(&Path, &str) -> Result<Option<Oid>, VcsError>,
    /// A file's bytes at a commit in the repository holding a folder, the path relative to that folder (a file name
    /// alone, no `./`); None when the commit holds no such path.
    pub blob_at: &'a dyn Fn(&Path, &Oid, &str) -> Result<Option<Vec<u8>>, VcsError>,
    /// The commits the head reaches and the base does not, oldest first: (folder, base, head).
    pub commits_between: &'a dyn Fn(&Path, &Oid, &Oid) -> Result<Vec<Oid>, VcsError>,
    /// What one commit stores: its parents and its author among them.
    pub commit_details: &'a dyn Fn(&Path, &Oid) -> Result<CommitDetails, VcsError>,
    /// git's verdict on one commit's signature, and its signer.
    pub commit_signature: &'a dyn Fn(&Path, &Oid) -> Result<CommitSignature, VcsError>,
    /// A file's bytes in the working tree; None when it cannot be read.
    pub now_bytes: &'a dyn Fn(&Path) -> Option<Vec<u8>>,
    /// The rules of a rule file that `cctao check`, run in a folder, settles as having no file before any engine runs.
    pub no_file_rules: &'a dyn Fn(&RuleFile, &Path) -> Vec<engines::NoFileRule>,
    pub ruff_project_rule: &'a dyn Fn(&RuleFile, &Path) -> Result<Option<rules::Rule>, String>,
}
