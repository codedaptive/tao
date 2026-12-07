//! `GIT`: git as an entry, judging what a change since the base touches.

use super::{git_params, git_refusal, run_git};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, VersionProbe};
use crate::types::ParseError;
use rules::Engine;

/// git run by its own flow, `run_git`, for two checks (`git_refusal` refuses any other before anything runs), each
/// judged against the check's base (`Host::base`). No source file is parsed; git's own listings are read.
///
/// `test_ratio` counts the lines the change adds: ccvcslib's `added_lines` for tracked files and every line of each
/// untracked file git does not ignore, each file in the rule's scope counted as test when `test_paths` matches it and
/// as code otherwise. A change that adds at least `floor` lines of test and more than `max_ratio` lines of test per
/// line of code gets one finding, at the first added line of the test file with the most added lines. Its params:
/// `max_ratio` (a number from 0.1 to 100), `floor` (a whole number from 0 to 100000) and `test_paths` (a non-empty
/// list of globs).
///
/// `co_change`: a change that touches a file matching `changed` (in the rule's scope) must touch one matching `with`.
/// The changed files are ccvcslib's `changes` from the base to the working tree plus the untracked files git does not
/// ignore; a renamed file counts under its new path, and under its old path when nothing is left there. When none
/// matching `with` changed, one finding sits at the first, in path order, of the changed files matching `changed` in
/// the rule's scope, at its first added line, or with no line when it has none. Its params: `changed` and `with`, each
/// a non-empty list of globs.
///
/// The params are checked by `git_params` and refused before anything runs when missing, wrong or not read by the
/// rule's check. With no base the rule is not available with `rules::ONLY_WITH_BASE_WHY`, never clean. A git rule
/// runs alone (`shares_with`). No check run is counted, so its `raw_chars` is `None`: the answers come from git's own
/// listings, which are not output a reader would otherwise read, and counting the diff text would inflate the
/// savings. The flow never reads engine output, so `read` only says so; `entry_cmd` and `args`, `after` and
/// `config` are not used. git never says it does not know a check, so `unknown` gives `None`. The version is the
/// word after "git version" in `git --version`.
pub static GIT: Entry = Entry {
    name: "git",
    engine: Engine::Git,
    program: "git",
    needs: &["git"],
    never: None,
    args: &[],
    pick: Pick::None,
    params: Params::Flow { check: git_params },
    config: None,
    after: &[],
    narrow: Narrow::Cannot,
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &["2.56"],
    refuse: git_refusal,
    unknown: |_, _| None,
    read: |_, _, _, _| Err(ParseError { why: "git output is never read: the git entry's flow reads the change".to_string() }),
    run: run_git,
};
