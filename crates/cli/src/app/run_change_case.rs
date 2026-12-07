//! `run_change_case`: one case of an only_with_base rule, run as a change against a base commit in a folder of its
//! own that is removed after it.

use super::judge_case::judge_case;
use super::write_case_files::write_case_files;
use super::BaselineWorld;
use crate::output::CaseVerdict;
use engines::{NotAvailableCause, RuleRun};
use rules::{Finding, Rule, RuleCases, RuleFile, RuleOutcome};
use std::io::Write;
use std::path::Path;

/// Runs `rule` alone on its failing case (`failing`) or its passing case as a change against the case's base commit,
/// and judges what it gave against the expected finding (`judge_case`) after the comparison `cctao check --base`
/// makes by default (`report::keep_caused`): the rule runs once on the committed base, before the change is written,
/// and again after; a finding the base run also gave (up to its count) is dropped, while a `git` engine finding and
/// an ast-grep count-mode rule's finding (`report::change_rule_ids`) are kept as they come. The
/// failing case's base commits the passing files, then the failing files are written over them; the passing case's
/// base is the empty folder, then the passing files are written. Files are written only inside the case folder
/// (`write_case_files`). A file that cannot be placed or written, a base that cannot be committed, a run on the base
/// that failed or is not available, or a comparison that cannot be made is broken, with its why. Once the folder is
/// made it is always removed, whatever the case came to; a folder that cannot be removed is a
/// `cctao: cannot remove the case folder <folder>: <e>` line on `err` and leaves the verdict as it is. Write errors
/// on `err` are ignored.
pub(crate) fn run_change_case(
    rule: &Rule,
    failing: bool,
    cases: &RuleCases,
    world: &BaselineWorld,
    err: &mut dyn Write,
) -> CaseVerdict {
    let folder = match (world.make_folder)() {
        Ok(folder) => folder,
        Err(e) => return CaseVerdict::Broken { why: format!("cannot make the case folder: {e}") },
    };
    let verdict = match change_outcome(rule, failing, cases, &folder, world) {
        Ok((outcome, cause)) => judge_case(failing, &outcome, cause, &cases.expected),
        Err(why) => CaseVerdict::Broken { why },
    };
    if let Err(e) = (world.remove_folder)(&folder) {
        let _ = writeln!(err, "cctao: cannot remove the case folder {}: {e}", folder.display());
    }
    verdict
}

/// The case's base committed in `folder` and `rule` run there (the base run), then its change written and `rule` run
/// again with that base; the second run's findings kept by `report::keep_caused` against the base run's (a finding
/// both runs gave, by rule, path, line text and what, is dropped; a `git` engine finding and an ast-grep count-mode
/// rule's finding are kept as they come), with the second run's not-available cause; or the why of the first step
/// that failed.
fn change_outcome(
    rule: &Rule,
    failing: bool,
    cases: &RuleCases,
    folder: &Path,
    world: &BaselineWorld,
) -> Result<(RuleOutcome, Option<NotAvailableCause>), String> {
    let commit = || (world.commit_all)(folder).map_err(|e| format!("cannot commit the case's base: {e}"));
    let (base, change) = if failing {
        write_case_files(folder, &cases.passing, world)?;
        (commit()?, &cases.failing)
    } else {
        (commit()?, &cases.passing)
    };
    let rf = RuleFile { rules: vec![rule.clone()], ..RuleFile::new(folder.to_path_buf()) };
    let base_findings = base_findings(&rf, folder, &base, world)?;
    write_case_files(folder, change, world)?;
    let run = rule_run(&rf, folder, &base, world)?;
    match run.outcome {
        RuleOutcome::Findings(findings) => {
            let oid = report::Oid::parse(&base).ok_or_else(|| format!("the case's base {base:?} is not a commit id"))?;
            let kept = report::keep_caused(findings, &base_findings, &rf, folder, &oid, Path::new(""))
                .map_err(|e| format!("cannot compare the case with its base: {e}"))?;
            Ok((RuleOutcome::Findings(kept), run.not_available_cause))
        }
        other => Ok((other, run.not_available_cause)),
    }
}

/// The findings of the base run: `rf`'s one rule run in `folder` before the change is written; a run that failed or
/// is not available is the case's why.
fn base_findings(rf: &RuleFile, folder: &Path, base: &str, world: &BaselineWorld) -> Result<Vec<Finding>, String> {
    match rule_run(rf, folder, base, world)?.outcome {
        RuleOutcome::Findings(findings) => Ok(findings),
        RuleOutcome::Failed { stderr, .. } => Err(format!("the rule failed on the case's base: {}", stderr.trim())),
        RuleOutcome::NotAvailable { why, .. } => Err(format!("the rule is not available on the case's base: {why}")),
    }
}

/// `rf`'s one rule run by `world.run_rules` in `folder` against `base`; "the rule was not run" when the runs hold no
/// run of it.
fn rule_run(rf: &RuleFile, folder: &Path, base: &str, world: &BaselineWorld) -> Result<RuleRun, String> {
    let checked = (world.run_rules)(rf, folder, &[], Some(base));
    let ours = |run: &RuleRun| rf.rules.iter().any(|rule| rule.id == run.rule);
    checked.runs.into_iter().find(ours).ok_or_else(|| "the rule was not run".to_string())
}
