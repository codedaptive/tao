// codechi:test zut
//! Unit tests for out_of_play.rs: set-aside rules with their reason or "no reason given", base-only rules with and
//! without a base, flagged baseline and own rules including no file under the paths given, unflagged and unknown ids,
//! the first flag for an id, and the walk's rule-file order with the set-aside rules left out of the third list.

use crate::{out_of_play, CoversNothing, NotApplicable};
use rules::{Engine, Rule, RuleFile, NO_FILE_UNDER_PATHS_WHY};
use std::path::PathBuf;

const NEEDS_BASE: &str = "reports only what a change adds; run with --base";

fn at(position: usize, id: &str) -> Rule {
    Rule { position, ..Rule::new(id, Engine::Clippy, "lint") }
}

fn set_aside(position: usize, id: &str, why: Option<&str>) -> Rule {
    Rule { not_applicable: why.map(str::to_string), ..at(position, id) }
}

fn base_only(position: usize, id: &str) -> Rule {
    Rule { only_with_base: true, ..at(position, id) }
}

fn file(rules: Vec<Rule>, not_applicable_rules: Vec<Rule>) -> RuleFile {
    let mut file = RuleFile::new(PathBuf::from("."));
    file.rules = rules;
    file.not_applicable_rules = not_applicable_rules;
    file
}

fn flags(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs.iter().map(|(id, why)| (id.to_string(), why.to_string())).collect()
}

fn na(rule: &str, why: &str) -> NotApplicable {
    NotApplicable { rule: rule.to_string(), engine: Engine::Clippy, why: why.to_string() }
}

fn cn(rule: &str) -> CoversNothing {
    CoversNothing { rule: rule.to_string(), engine: Engine::Clippy }
}

#[test]
fn a_set_aside_rule_is_not_applicable_with_its_reason_and_not_dropped() {
    let rules = file(vec![], vec![set_aside(0, "swift-x", Some("param max not given"))]);
    assert_eq!(out_of_play(&rules, false, &[]), (vec![], vec![na("swift-x", "param max not given")], vec![]));
}

#[test]
fn a_set_aside_rule_with_no_reason_is_not_applicable_with_no_reason_given() {
    let rules = file(vec![], vec![set_aside(0, "py-y", None)]);
    assert_eq!(out_of_play(&rules, false, &[]), (vec![], vec![na("py-y", "no reason given")], vec![]));
}

#[test]
fn a_base_only_rule_is_listed_and_dropped_with_no_base_and_nowhere_with_one() {
    let rules = file(vec![base_only(0, "diff-only")], vec![]);
    assert_eq!(out_of_play(&rules, true, &[]), (vec![], vec![na("diff-only", NEEDS_BASE)], vec!["diff-only"]));
    assert_eq!(out_of_play(&rules, false, &[]), (vec![], vec![], vec![]));
    let flagged = flags(&[("diff-only", "no match")]);
    assert_eq!(out_of_play(&rules, true, &flagged), (vec![], vec![na("diff-only", NEEDS_BASE)], vec!["diff-only"]));
    assert_eq!(out_of_play(&rules, false, &flagged), (vec![cn("diff-only")], vec![], vec!["diff-only"]));
    let aside = file(vec![], vec![base_only(0, "diff-only")]);
    assert_eq!(out_of_play(&aside, true, &flagged), (vec![], vec![na("diff-only", "no reason given")], vec![]));
}

#[test]
fn a_flagged_baseline_rule_is_not_applicable_with_the_flag_why_and_dropped() {
    let rules = file(vec![at(0, "tm-swift-1")], vec![]);
    let flagged = flags(&[("tm-swift-1", "no Swift file")]);
    let listed = vec![na("tm-swift-1", "no Swift file")];
    assert_eq!(out_of_play(&rules, false, &flagged), (vec![], listed, vec!["tm-swift-1"]));
}

macro_rules! flagged_rule_cases {
    ($( $name:ident: $id:literal, $why:expr => $expected:expr; )*) => {
        $(
            #[test]
            fn $name() {
                let rules = file(vec![at(0, $id)], vec![]);
                let flagged = flags(&[($id, $why)]);
                assert_eq!(out_of_play(&rules, false, &flagged), $expected);
            }
        )*
    };
}

flagged_rule_cases! {
    own_rule_with_no_file_under_paths_is_not_applicable: "house-x", NO_FILE_UNDER_PATHS_WHY =>
        (vec![], vec![na("house-x", NO_FILE_UNDER_PATHS_WHY)], vec!["house-x"]);
    baseline_rule_with_no_file_under_paths_is_not_applicable: "tm-swift-1", NO_FILE_UNDER_PATHS_WHY =>
        (vec![], vec![na("tm-swift-1", NO_FILE_UNDER_PATHS_WHY)], vec!["tm-swift-1"]);
    own_rule_with_another_why_covers_nothing: "house-x", "no file matched" =>
        (vec![cn("house-x")], vec![], vec!["house-x"]);
}

#[test]
fn an_unflagged_rule_is_in_no_list() {
    assert_eq!(out_of_play(&file(vec![], vec![]), false, &[]), (vec![], vec![], vec![]), "empty");
    let rules = file(vec![at(0, "house-x")], vec![]);
    assert_eq!(out_of_play(&rules, true, &[]), (vec![], vec![], vec![]));
}

#[test]
fn a_flagged_id_naming_no_rule_is_ignored() {
    let rules = file(vec![at(0, "house-x")], vec![]);
    let flagged = flags(&[("ghost", "no file matched"), ("tm-ghost", "no Swift file")]);
    assert_eq!(out_of_play(&rules, false, &flagged), (vec![], vec![], vec![]));
}

#[test]
fn the_first_flag_for_an_id_gives_the_why() {
    let rules = file(vec![at(0, "tm-a")], vec![]);
    let flagged = flags(&[("tm-a", "first why"), ("tm-a", "second why")]);
    assert_eq!(out_of_play(&rules, false, &flagged), (vec![], vec![na("tm-a", "first why")], vec!["tm-a"]));
    let watch = Rule { severity: rules::Severity::Watch, ..at(0, "tmx") };
    let rules = file(vec![at(1, "a"), watch], vec![]);
    let flagged = flags(&[("a", "no match"), ("tmx", "first"), ("tmx", NO_FILE_UNDER_PATHS_WHY)]);
    assert_eq!(out_of_play(&rules, false, &flagged), (vec![cn("tmx"), cn("a")], vec![], vec!["tmx", "a"]), "watch");
}

#[test]
fn a_mix_is_listed_in_rule_file_order_with_set_aside_rules_never_dropped() {
    let rules = file(
        vec![at(3, "house-own"), base_only(1, "diff-only"), at(4, "tm-base"), at(5, "quiet")],
        vec![set_aside(4, "set-x", Some("why x")), set_aside(0, "set-flagged", None)],
    );
    let flagged = flags(&[("house-own", "no file matched"), ("tm-base", "no Swift file"), ("set-flagged", "no file")]);
    assert_eq!(
        out_of_play(&rules, true, &flagged),
        (
            vec![cn("house-own")],
            vec![
                na("set-flagged", "no reason given"),
                na("diff-only", NEEDS_BASE),
                na("tm-base", "no Swift file"),
                na("set-x", "why x"),
            ],
            vec!["diff-only", "house-own", "tm-base"],
        )
    );
}
