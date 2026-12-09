//! `run_rules_at_base`: the rules a list of ids names run on a working copy of a base commit. It runs git and engines
//! and writes the real filesystem, so it has no unit-test sibling: its proof is the zone integration tests in
//! tests/base_run.rs.

use crate::base_checked::base_checked;
use crate::rules_by_id::rules_by_id;
use crate::types::CheckedRules;
use crate::unknown_rule_run::unknown_rule_run;
use rules::{RelPath, RuleFile};
use std::path::Path;

/// One check of the rules of `file` whose ids `ids` names, on the base commit `base` names (cli's `--base`). `runs` is
/// each of those rules' run, in rule-file order, then a `Failed` run with no exit code, `no rule <id> in the rule
/// file`, for each id the rule file does not hold, in the order given, each once; `engines` names the engines of the
/// rules held, as `run_rules_versioned_at` names them.
///
/// The rules run as `run_rules_versioned_at` runs them, with the base's commit as the run's base, so an
/// `only_with_base` rule runs, in a working copy of the base made from the top of `repo`'s repository as the child
/// `base` of a new folder `cctao-base-<pid>-<n>` in the system temp folder; nothing in the repository changes and
/// nothing runs on the working tree. The rule file's folder (`file.folder`, relative to `repo` unless absolute) is at
/// the same relative place in the copy; when the base has no folder there, every rule is findings, none. Into the
/// copy, at the same relative places, go a link to each entry the head ignores and each nested repository it tracks
/// (on unix a symbolic link; on Windows a junction for a folder and a hard link for a file), unless the copy already
/// holds something there or an entry already linked covers it; an entry missing from the head (nothing there, or a
/// link leading nowhere) is skipped, the copy keeping what the checkout left there; a `Cargo.lock` among them is
/// copied instead, so an engine rewriting it never writes the head's, and a `compile_commands.json` or
/// `compile_flags.txt` that is a file is written in with its paths under the head's top moved under the copy's, so
/// the run compiles against the base's files. `only` is the head's, plus the base path of each file renamed since the
/// base whose new path an `only` entry covers; empty checks the whole folder. Findings are as the run gives
/// them, relative to the rule file's folder, filtered by nothing else.
///
/// A rule file folder outside `repo`, a `base` that names no revision (`<base>: not a revision in this repository`),
/// or a copy, a link, a copied `Cargo.lock` or a rewritten compile database that cannot be made (`cannot rewrite
/// <entry> into the base copy: <err>` for a database that cannot be read, parsed or written) makes every rule held
/// `Failed` with no exit code and that why; a git error
/// is the outcome git's failure gives (git not on PATH is `NotAvailable`). Any other outcome is the run's, as it is.
/// The folder holding the copy is removed every time this call made it, whatever the run came to: each link as a
/// link, never followed, then that folder with the copy in it. The removal never reaches a folder not this call's: a
/// folder already at its path is left alone and every rule is `Failed`. A folder that cannot be removed is the line
/// `cctao: cannot remove the base copy <folder>: <error>` on stderr; the outcome is unchanged.
pub fn run_rules_at_base(file: &RuleFile, repo: &Path, only: &[RelPath], base: &str, ids: &[String]) -> CheckedRules {
    let (picked, unknown) = rules_by_id(file, ids);
    let mut checked = base_checked(&picked, repo, only, base);
    checked.runs.extend(unknown.iter().map(|id| unknown_rule_run(id)));
    checked
}
