//! `CheckWorld`: what `cctao check` needs from git, the disk, the engines, the report, the approval check, the home folder, the clock and
//! the CODETEAM_SESSION variable, as eleven seams.

use super::BaseError;
use ccvcslib::VcsError;
use engines::{Availability, CheckedRules};
use report::{ApprovalCheck, Oid, Report, ReportError};
use rules::{Engine, Problem, RelPath, RuleFile, RuleOutcome};
use std::path::{Path, PathBuf};

/// `CheckWorld::real()` wires `git_toplevel`, `Path::is_file`, `RuleFile::read`, `git_rev_parse` (git through
/// ccvcslib), `engines::run_rules_versioned_at` (given the base commit, `None` without one), `availability_at`,
/// `report::build_report_with_no_files_checked`, `approval_check_at` over git through ccvcslib, the home folder from the environment (HOME; USERPROFILE on Windows), the
/// system clock and CODETEAM_SESSION from the environment; a unit test passes closures, so `cctao check` is tested
/// without running git or an engine, reading the disk or the environment, or looking at PATH.
pub struct CheckWorld<'a> {
    /// The top of the repository holding a folder.
    pub toplevel: &'a dyn Fn(&Path) -> Result<PathBuf, VcsError>,
    /// Whether a rule file is there.
    pub exists: &'a dyn Fn(&Path) -> bool,
    /// The rule file read and checked, or its problems.
    pub read: &'a dyn Fn(&Path) -> Result<RuleFile, Vec<Problem>>,
    /// The commit a revision names in a repository; None when it names none.
    pub rev_parse: &'a dyn Fn(&Path, &str) -> Result<Option<Oid>, VcsError>,
    /// Every rule run by its engine over the rule file's folder (relative to the repository), cut to the paths given,
    /// against the base commit given (`None` without one), in rule-file order, each with its engine and the
    /// characters its counted run printed; and each distinct engine the rules name, once, with its version (None when
    /// it could not be read).
    pub run_rules: &'a dyn Fn(&RuleFile, &Path, &[RelPath], Option<&str>) -> CheckedRules,
    /// Whether cctao finds an engine for a rule file in the folder given (its program, from the folder's
    /// node_modules/.bin for ESLint, else PATH); nothing is run.
    pub availability: &'a dyn Fn(Engine, &Path) -> Availability,
    /// The report of the outcomes, new findings only when given `(repository, base commit)`; the fourth argument is
    /// the rules the engines found no file for, each (rule id, the engines' why), in run order; the last is the
    /// approval check, whose unverified exceptions silence nothing.
    pub build_report: &'a dyn Fn(
        &RuleFile,
        Vec<(String, RuleOutcome)>,
        Option<(&Path, &Oid)>,
        Vec<(String, String)>,
        &ApprovalCheck,
    ) -> Result<Report, ReportError>,
    /// The approval check against a base: given the rule file's path as found, now's rule file, the base commit and
    /// the `--base` revision as given, the governing `[approvals]`'s `by` and each exception the change brings that is
    /// not verified, with its why (SPEC-rules WO-rules-10). Err is a usage error (git's words, or a base rule file that
    /// cannot be read) or the base rule file's problems labelled `<path> (at <rev>)`.
    pub approvals: &'a dyn Fn(&Path, &RuleFile, &Oid, &str) -> Result<ApprovalCheck, BaseError>,
    /// The user's home folder, where the savings switch and log and the telemetry file live; None when its variable
    /// (HOME; USERPROFILE on Windows) is unset or empty.
    pub home: &'a dyn Fn() -> Option<PathBuf>,
    /// Seconds since the Unix epoch, for the savings log line and the telemetry line.
    pub now: &'a dyn Fn() -> u64,
    /// CODETEAM_SESSION as the environment gives it (lossy UTF-8); None when it is unset. It gates the savings count
    /// (without one no engine run is counted), names the session's store of counted runs under the home folder, and
    /// names the session on the log line. Any value is passed through: one that is empty or not a plain file name
    /// counts nothing (`session_counts`).
    pub session: &'a dyn Fn() -> Option<String>,
}
