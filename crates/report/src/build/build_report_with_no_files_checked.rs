//! `build_report_with_no_files_checked`: the report of a check, given the rules with no file and cli's approval check.
//! No sibling unit test: it is git, clock and file-system wiring, covered by the ZITs `tests/new_only.rs` and
//! `tests/no_base.rs`.

use super::{assemble_report_checked, ReportDay};
use crate::base::{fold_untracked, top_and_folder};
use crate::exceptions::today;
use crate::{fold_added_files, keep_added, ApprovalCheck, BaseMode, Oid, Report, ReportError};
use ccvcslib::{AddedLines, ChangesSince, GitVcs, Revision, Vcs};
use rules::{RuleFile, RuleOutcome};
use std::collections::BTreeMap;
use std::ops::Range;
use std::path::{Path, PathBuf};

/// The report of `outcomes` under `rules`, its exceptions looked up with `RuleFile::exception_on` given today's UTC day
/// (read once from the clock); an exception past its `expires` day silences nothing. The report's `date` is that day's
/// "YYYY-MM-DD" text; its `expired` lists the exceptions past their `expires` day on that same day, and
/// `exceptions_in_force` counts the others. With no base every finding is new, except that an `only_with_base` rule's
/// outcomes are dropped (see `out_of_play`), nothing else is run or read, and `base_mode` is None. With a base,
/// `(repository, resolved base id)`, this is the added-lines mode, so `base_mode` is `BaseMode::AddedLines`: only
/// findings on lines added since the base are new: lines git adds against it in the work tree, untracked files whole,
/// files added since the base whole (git gives an empty or binary one no added lines), and every path under an
/// untracked nested repository. A finding with no line is new when its file gained a line, so a file that only
/// lost lines brings none; every finding of a git rule is new whatever its line (see `keep_added`). The added lines,
/// the untracked entries and the changed paths are asked of ccvcslib at the repository top as git gave it, so a
/// subfolder `repository` still covers the whole working copy. Finding paths are relative to the rule file's folder,
/// taken relative to the top (see `top_and_folder`). A failed ccvcslib question is `ReportError::Vcs`; a folder or top
/// that cannot be canonicalized, or a folder outside the repository, is `ReportError::Folder`.
///
/// `no_files` holds the rules the engines found no file for, each as (rule id, the engines' why). A flagged rule of
/// the repository's own is listed under `covers_nothing` unless its why is `rules::NO_FILE_UNDER_PATHS_WHY`; a flagged
/// baseline rule (its id starts "tm-"), or any flagged rule with that why, under `not_applicable` with that why. A rule
/// set aside as not applicable keeps its own reason, and with no base an
/// `only_with_base` rule keeps "reports only what a change adds; run with --base", whatever the flag. The outcomes of a
/// flagged rule of `rules.rules` are dropped, a failed one included, so the caller flags only a rule its engine settled
/// as having no file (engines tests a refusal first); a flagged rule set aside in `not_applicable_rules` keeps its own
/// reason and its outcomes; a flagged id naming no rule of the file is ignored (see `out_of_play`).
///
/// The report's `record` holds the telemetry record's rules (see `rules_record`), from the same outcomes; with a base,
/// its findings are cut by the same added-lines map asked of ccvcslib once. A watch rule's outcomes reach only `record`
/// (see `assemble_report_checked`).
///
/// `check` is cli's approval check (see `ApprovalCheck`): an exception it found not verified silences nothing and is
/// listed in `unverified`, and `approvals` carries its `by` and `checked`. With no base cli checks nothing and hands
/// `by` as the governing table gives it, `checked` false and no `unverified` entries.
pub fn build_report_with_no_files_checked(
    rules: &RuleFile,
    outcomes: Vec<(String, RuleOutcome)>,
    base: Option<(&Path, &Oid)>,
    no_files: Vec<(String, String)>,
    check: &ApprovalCheck,
) -> Result<Report, ReportError> {
    let (day, date) = today();
    let today = ReportDay { day, date };
    let Some((repo, oid)) = base else {
        return Ok(assemble_report_checked(rules, outcomes, None, today, &no_files, |findings| findings, check));
    };
    let (top, folder) = top_and_folder(rules, repo)?;
    let vcs = GitVcs::default();
    let revision = Revision(oid.as_str().to_string());
    let mut lines = by_path(vcs.added_lines(&top, &revision, &[]).map_err(ReportError::Vcs)?);
    let under = fold_untracked(&mut lines, vcs.untracked_entries(&top).map_err(ReportError::Vcs)?);
    fold_added_files(
        &mut lines,
        vcs.changes(&top, &ChangesSince::Revision(revision))
            .map_err(ReportError::Vcs)?
            .map_or_else(Vec::new, |changes| changes.paths),
    );
    let keep_new = |findings| keep_added(findings, &lines, &under, &folder);
    let report = assemble_report_checked(rules, outcomes, Some(oid.clone()), today, &no_files, keep_new, check);
    Ok(Report { base_mode: Some(BaseMode::AddedLines), ..report })
}

/// ccvcslib's added lines keyed by path, in the shape `keep_added` reads: each run `start..end` as it is (both
/// 1-based, end exclusive), and a file that only lost lines kept with no ranges.
fn by_path(added: Vec<AddedLines>) -> BTreeMap<PathBuf, Vec<Range<u32>>> {
    added
        .into_iter()
        .map(|file| (file.path, file.lines.into_iter().map(|run| run.start..run.end).collect()))
        .collect()
}
