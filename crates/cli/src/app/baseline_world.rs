//! `BaselineWorld`: what `cctao baseline test` needs from the built-in sets, the disk, git and the engines, as seven
//! seams.

use engines::CheckedRules;
use rules::{Problem, RelPath, Rule, RuleFile};
use std::path::{Path, PathBuf};

/// `BaselineWorld::real()` wires the sets built into cctao, case folders under the system temp folder, the real disk,
/// the case's git repository made, staged and committed through ccvcslib, and `engines::run_rules_versioned_at` (given
/// the case's base commit, `None` without one); a unit test passes closures, so `cctao baseline test` is tested
/// without touching the disk or running git or an engine.
pub struct BaselineWorld<'a> {
    /// Every set cctao carries, as ("name@version", ready), in cctao's order: without `--set`, the ready ones are
    /// tested in this order.
    pub default_sets: &'a [(String, bool)],
    /// The rules of the set "name@version", in the set's order, whatever its ready mark; a set that cannot be read is
    /// its problems (rules' `Problem`s: their line and column index rules' own text, not the user's).
    pub rules_of: &'a dyn Fn(&str) -> Result<Vec<Rule>, Vec<Problem>>,
    /// A new empty folder for one case.
    pub make_folder: &'a dyn Fn() -> std::io::Result<PathBuf>,
    /// Writes text at a path, making its parent folders.
    pub write_file: &'a dyn Fn(&Path, &str) -> std::io::Result<()>,
    /// Stages every file in a case folder and commits it (an empty commit when there is none); the commit's id.
    pub commit_all: &'a dyn Fn(&Path) -> std::io::Result<String>,
    /// Removes a case folder and all in it.
    pub remove_folder: &'a dyn Fn(&Path) -> std::io::Result<()>,
    /// Every rule of the rule file run by its engine in the repository given, cut to the paths given (none cuts
    /// nothing), against the base commit given (`None` without one), each with its outcome. A change case calls it
    /// twice: on its committed base before its change is written, then after.
    pub run_rules: &'a dyn Fn(&RuleFile, &Path, &[RelPath], Option<&str>) -> CheckedRules,
}
