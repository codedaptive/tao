use ports::{CommitDetails, CommitSignature, RepoError};
use report::Oid;
use rules::{Problem, RuleFile};
use std::path::{Path, PathBuf};

pub struct RulesWorld<'a> {
    pub toplevel: &'a dyn Fn(&Path) -> Result<PathBuf, RepoError>,
    /// Whether a rule file is there.
    pub exists: &'a dyn Fn(&Path) -> bool,
    /// The rule file read and checked, or its problems.
    pub read: &'a dyn Fn(&Path) -> Result<RuleFile, Vec<Problem>>,
    pub availability: &'a dyn Fn(&rules::Rule, &Path) -> engines::Availability,
    pub installed: &'a dyn Fn(rules::Engine, &Path) -> engines::Availability,
    pub version: &'a dyn Fn(rules::Engine, &Path) -> Option<String>,
    /// Whole seconds since the Unix epoch; the UTC day holding it decides which exceptions have expired.
    pub now: &'a dyn Fn() -> u64,
    pub rev_parse: &'a dyn Fn(&Path, &str) -> Result<Option<Oid>, RepoError>,
    pub blob_at: &'a dyn Fn(&Path, &Oid, &str) -> Result<Option<Vec<u8>>, RepoError>,
    pub commits_between: &'a dyn Fn(&Path, &Oid, &Oid) -> Result<Vec<Oid>, RepoError>,
    pub commit_details: &'a dyn Fn(&Path, &Oid) -> Result<CommitDetails, RepoError>,
    pub commit_signature: &'a dyn Fn(&Path, &Oid) -> Result<CommitSignature, RepoError>,
    /// A file's bytes in the working tree; None when it cannot be read.
    pub now_bytes: &'a dyn Fn(&Path) -> Option<Vec<u8>>,
    /// The rules of a rule file that `cctao check`, run in a folder, settles as having no file before any engine runs.
    pub no_file_rules: &'a dyn Fn(&RuleFile, &Path) -> Vec<engines::NoFileRule>,
    pub ruff_project_rule: &'a dyn Fn(&RuleFile, &Path) -> Result<Option<rules::Rule>, String>,
}
