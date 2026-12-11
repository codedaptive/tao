//! `CheckWorld`: what `cctao check` needs from git, the disk, the engines, the ruff settings, the report, the approval
//! check, the home folder, the clock, the environment's variables and the bound on the state folder, as seventeen seams.

use super::{BaseError, RuffNotRead};
use crate::StateBound;
use ccvcslib::VcsError;
use engines::ruff::SettingsSilenced;
use engines::{Availability, CheckedRules};
use report::{ApprovalCheck, Oid, Report, ReportError};
use rules::{Engine, Finding, Problem, RelPath, Rule, RuleFile, RuleOutcome};
use std::path::{Path, PathBuf};

/// `CheckWorld::real()` wires `git_toplevel`, `Path::is_file`, `RuleFile::read`, `git_rev_parse` (git through
/// ccvcslib), `engines::run_rules_versioned_at` (given the base commit, `None` without one),
/// `engines::run_rules_at_base`, `availability_at`, `engines::ruff::ruff_project_rule`, `ruff_not_read_at`,
/// `engines::ruff::silenced_by_settings`, `report::build_report_with_no_files_checked`,
/// `report::build_report_compared_checked`, `approval_check_at` over git through ccvcslib, the home folder from the
/// environment (HOME; USERPROFILE on Windows), the system clock, the process environment and `StateBound::DEFAULT`; a
/// unit test passes closures, so `cctao check` is tested without running git or an engine, reading the disk or the
/// environment, or looking at PATH.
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
    /// The rules of the ids given (the last argument) run on a copy of the base commit (the fourth, its full id),
    /// for the comparison: the rule file, the folder and the paths are those the head run got. Each held rule's run
    /// in rule-file order, then a failed run for each id the rule file lacks, and each engine they name with its
    /// version.
    pub run_rules_at_base: &'a dyn Fn(&RuleFile, &Path, &[RelPath], &str, &[String]) -> CheckedRules,
    /// Whether cctao finds an engine for a rule file in the folder given (its program, from the folder's
    /// node_modules/.bin for ESLint, else PATH); when found, its version is probed
    /// (once per process) and must be in a tested line or newer than every one.
    pub availability: &'a dyn Fn(Engine, &Path) -> Availability,
    /// The rule `ruff-project` for the rule file in the repository given, when the project's ruff settings select
    /// codes; None otherwise.
    pub ruff_project_rule: &'a dyn Fn(&RuleFile, &Path) -> Option<Rule>,
    /// The ruff settings files under the rule file's folder in the repository given that no ruff run reads, and the
    /// settings files the ruff runs pass, each relative to the repository's top.
    pub ruff_not_read: &'a dyn Fn(&RuleFile, &Path) -> RuffNotRead,
    /// What the project's and Tao's ruff silencers took out of the check whose runs are the last argument, given the
    /// rule file, its path as found, the repository and the paths given; Err with the why when the count cannot be
    /// made.
    pub silenced_by_settings:
        &'a dyn Fn(&RuleFile, &Path, &Path, &[RelPath], &CheckedRules) -> Result<Vec<SettingsSilenced>, String>,
    /// The report of the outcomes, new findings only, by the added lines, when given `(repository, base commit)`; the
    /// fourth argument is the rules the engines found no file for, each (rule id, the engines' why), in run order; the
    /// last is the approval check, whose unverified exceptions silence nothing.
    pub build_report: &'a dyn Fn(
        &RuleFile,
        Vec<(String, RuleOutcome)>,
        Option<(&Path, &Oid)>,
        Vec<(String, String)>,
        &ApprovalCheck,
    ) -> Result<Report, ReportError>,
    /// The report of the outcomes by the comparison against `(repository, base commit)`: only the findings the change
    /// caused are new, judged against the base findings (the fourth argument); the fifth is the rules the engines
    /// found no file for, each (rule id, the engines' why), in run order; the last is the approval check, as for
    /// `build_report`.
    pub build_report_compared: &'a dyn Fn(
        &RuleFile,
        Vec<(String, RuleOutcome)>,
        (&Path, &Oid),
        Vec<Finding>,
        Vec<(String, String)>,
        &ApprovalCheck,
    ) -> Result<Report, ReportError>,
    /// The approval check against a base: given the rule file's path as found, now's rule file, the base commit and
    /// the `--base` revision as given, the governing `[approvals]`'s `by` and each exception the change brings that is
    /// not verified, with its why (SPEC-rules WO-rules-10). Err is a usage error (git's words, or a base rule file that
    /// cannot be read) or the base rule file's problems labelled `<path> (at <rev>)`.
    pub approvals: &'a dyn Fn(&Path, &RuleFile, &Oid, &str) -> Result<ApprovalCheck, BaseError>,
    /// The user's home folder, where the user's config and the state folder live; None when its variable
    /// (HOME; USERPROFILE on Windows) is unset or empty.
    pub home: &'a dyn Fn() -> Option<PathBuf>,
    /// Seconds since the Unix epoch, for the savings log line and the telemetry line.
    pub now: &'a dyn Fn() -> u64,
    /// The value of the named environment variable (lossy UTF-8); None when it is unset. `cctao check` reads
    /// CCTAO_SESSION and CODETEAM_SESSION (the session, `pick_session`) and CCTAO_TOKENS_SAVED (the line's switch,
    /// `savings_line_on`) through it.
    pub env: &'a dyn Fn(&str) -> Option<String>,
    /// The bound on the state folder: the size at which a log file rotates and a session's keys file starts anew,
    /// and how long a keys file may stay unchanged before a check that writes keys removes it.
    pub bound: StateBound,
}
