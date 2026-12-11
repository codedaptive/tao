//! `RulesWorld`: what `cctao rules` needs from git, the disk, the engines and the clock, as fourteen seams.

use ccvcslib::{CommitDetails, CommitSignature, VcsError};
use report::Oid;
use rules::{Problem, RuleFile};
use std::path::{Path, PathBuf};

/// `run` passes `git_toplevel`, `Path::is_file`, `RuleFile::read`, `availability_at`, `version_at`, `now_secs`,
/// `git_rev_parse`, a ccvcslib file read for `blob_at`, `git_commits_between`, `git_commit_details`,
/// `git_commit_signature`, a working-tree file read for `now_bytes`, `engines::no_file_rules` and
/// `engines::ruff::ruff_project_rule`; a unit test passes closures, so `run_rules` is tested without running git,
/// reading the disk or the clock, or looking at PATH.
pub struct RulesWorld<'a> {
    /// The top of the repository holding a folder.
    pub toplevel: &'a dyn Fn(&Path) -> Result<PathBuf, VcsError>,
    /// Whether a rule file is there.
    pub exists: &'a dyn Fn(&Path) -> bool,
    /// The rule file read and checked, or its problems.
    pub read: &'a dyn Fn(&Path) -> Result<RuleFile, Vec<Problem>>,
    /// Whether cctao finds an engine for a rule file in the folder given (its program, from the folder's
    /// node_modules/.bin for ESLint, else PATH); nothing is run.
    pub availability: &'a dyn Fn(rules::Engine, &Path) -> engines::Availability,
    /// The version installed for an engine in the folder given, the folder `availability` is asked of; None when it
    /// cannot be read. Only the listing asks it, to warn on `err` about an engine newer than engines tested.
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
    /// The rule `ruff-project` for a rule file in the repository given, when the project's own ruff settings select
    /// codes; None when they select none.
    pub ruff_project_rule: &'a dyn Fn(&RuleFile, &Path) -> Option<rules::Rule>,
}
