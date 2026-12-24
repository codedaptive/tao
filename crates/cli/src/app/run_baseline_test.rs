use super::case_rule::case_rule;
use super::json_controls::json_controls;
use super::run_case::run_case;
use super::run_change_case::run_change_case;
use super::write_failure::write_failure;
use super::write_newer_warnings::write_newer_warnings;
use super::BaselineWorld;
use crate::output::{baseline_exit, baseline_json, baseline_next, baseline_text, BaselineRuleResult, CaseVerdict};
use crate::{BaselineArgs, UsageError};
use rules::{Problem, Rule};
use serde_json::Value;
use std::cell::RefCell;
use std::io::Write;

fn engine_ran(runs: &[engines::RuleRun], engine: rules::Engine) -> bool {
    runs.iter().any(|run| {
        run.engine == engine
            && run.not_available_cause != Some(engines::NotAvailableCause::EngineNotOnPath)
            && (run.raw_chars.is_some() || run.files.as_deref() != Some(&[]))
    })
}

pub fn run_baseline_test(args: &BaselineArgs, world: &BaselineWorld, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    super::report_to::report_to(out, err, |out, err| baseline_test_body(args, world, out, err))
}

fn baseline_test_body(args: &BaselineArgs, world: &BaselineWorld, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let sets: Vec<&str> = match &args.set {
        Some(set) => vec![set.as_str()],
        None => world.default_sets.iter().filter(|(_, ready)| *ready).map(|(set, _)| set.as_str()).collect(),
    };
    let mut taken = Vec::new();
    for set in sets {
        match (world.rules_of)(set) {
            Ok(rules) => taken.push((set, rules)),
            Err(problems) => return write_failure(&unreadable(set, problems), args.json, out, err),
        }
    }
    let ran = RefCell::new(Vec::new());
    let collecting = |rf: &_, repo: &_, paths: &_, base: Option<&str>| {
        let checked = (world.run_rules)(rf, repo, paths, base);
        ran.borrow_mut().extend(
            checked.engines.iter().filter(|e| engine_ran(&checked.runs, e.engine))
                .map(|e| report::EngineVersion::new(e.engine, e.version.clone())),
        );
        checked
    };
    let world = &BaselineWorld { run_rules: &collecting, ..*world };
    let mut results = Vec::new();
    for (set, rules) in &taken {
        for rule in rules {
            let (failing, passing) = case_verdicts(rule, world, err);
            results.push(BaselineRuleResult {
                set: set.to_string(),
                rule: rule.id.clone(),
                engine: rule.engine,
                failing,
                passing,
            });
        }
    }
    write_newer_warnings(&ran.borrow(), err);
    let exit = baseline_exit(&results);
    let next = baseline_next(exit, &results);
    if args.json {
        let mut object = baseline_json(&results);
        if let Value::Object(map) = &mut object {
            map.insert("exit".to_string(), Value::from(exit));
            map.insert("next".to_string(), Value::from(next));
        }
        let _ = writeln!(out, "{}", json_controls(&object.to_string()));
    } else {
        let _ = writeln!(out, "{}next: {next}", baseline_text(&results));
    }
    exit
}

/// The verdicts of `rule`'s failing and passing cases: broken on both when its set carries no cases for it; else
/// each case run with its own params (`case_rule`), or not applicable with `case_rule`'s why, unrun, when the case
/// lacks a required param.
fn case_verdicts(rule: &Rule, world: &BaselineWorld, err: &mut dyn Write) -> (CaseVerdict, CaseVerdict) {
    let Some(c) = rule.cases() else {
        return (no_cases(), no_cases());
    };
    let mut verdict = |failing: bool| match case_rule(rule, failing) {
        Err(why) => CaseVerdict::NotApplicable { why },
        Ok(r) if r.only_with_base => run_change_case(&r, failing, c, world, err),
        Ok(r) => {
            let files = if failing { &c.failing } else { &c.passing };
            run_case(&r, failing, files, &c.expected, world, err)
        }
    };
    (verdict(true), verdict(false))
}

/// The verdict of each case of a rule its set carries no cases for.
fn no_cases() -> CaseVerdict {
    CaseVerdict::Broken { why: "the set carries no cases for this rule".to_string() }
}

/// The usage error of a set that cannot be read: its first problem's what and fix. The problem's line and column index
/// the rule file rules made for the set, not one the user wrote, so they are not shown.
fn unreadable(set: &str, problems: Vec<Problem>) -> UsageError {
    problems.into_iter().next().map_or_else(
        || UsageError {
            what: format!("cannot read baseline set \"{set}\""),
            fix: "Run cctao help to see the commands.".to_string(),
        },
        |first| UsageError { what: first.what, fix: first.fix },
    )
}
