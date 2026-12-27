// codechi:test zut
use super::next_step;
use engines::NotAvailableCause::{self, EngineNotOnPath, HelperNotOnPath, NoCargoProject, Other, UnknownCheck};
use report::NotAvailable;
use rules::Engine;
use std::path::Path;

const CARGO_WHY: &str = "no Cargo.toml at or above the rule file's folder";
const UNKNOWN_WHY: &str =
    "ruff 0.6.9 does not know the check `F999`: Unknown rule selector `F999` in `select` from the CLI";

type Entry = (NotAvailable, Option<NotAvailableCause>);

fn file() -> &'static Path {
    Path::new("repo/tao.toml")
}

fn step(exit: u8, fix: Option<&str>, entries: &[Entry]) -> String {
    let pairs: Vec<_> = entries.iter().map(|(entry, cause)| (entry, *cause)).collect();
    next_step(exit, fix, file(), &pairs, false, false)
}

fn entry(engine: Engine, why: &str, cause: Option<NotAvailableCause>) -> Entry {
    (NotAvailable { rule: "r".to_string(), engine, why: why.to_string() }, cause)
}

fn absent(engine: Engine) -> Entry {
    let program = match engine {
        Engine::Clippy => "cargo-clippy",
        Engine::Tessera => "ts",
        other => other.name(),
    };
    entry(engine, &format!("{program} not found on PATH"), Some(EngineNotOnPath))
}

#[test]
fn exit_0_has_nothing_to_do_whatever_the_other_arguments() {
    assert_eq!(step(0, None, &[]), "nothing to do");
    assert_eq!(step(0, Some("Write it."), &[absent(Engine::Ruff)]), "nothing to do");
    let rows = [
        ("text uncertain", 0, false, true, "nothing to fix in what was checked; the uncertain entries above were not checked clean"),
        ("json uncertain", 0, true, true, "nothing to fix in what was checked; the entries in uncertain were not checked clean"),
        ("text clean", 0, false, false, "nothing to do"),
        ("json clean", 0, true, false, "nothing to do"),
        ("findings uncertain", 1, false, true, "fix the findings above, or add an approved [[exception]] with its expires date to repo/tao.toml"),
    ];
    for (case, exit, json, uncertain, expected) in rows {
        assert_eq!(next_step(exit, None, file(), &[], json, uncertain), expected, "{case}");
    }
}

#[test]
fn exit_1_fixes_the_findings_or_adds_an_exception_to_the_rule_file() {
    assert_eq!(
        step(1, Some("Write it."), &[absent(Engine::Ruff)]),
        "fix the findings above, or add an approved [[exception]] with its expires date to repo/tao.toml"
    );
}

#[test]
fn exit_2_gives_the_fix() {
    assert_eq!(
        step(2, Some("Run cctao help to see the commands."), &[absent(Engine::Ruff)]),
        "Run cctao help to see the commands."
    );
}

#[test]
fn exit_2_without_a_fix_points_at_the_error() {
    assert_eq!(step(2, None, &[]), "see the error above");
}

#[test]
fn exit_3_names_the_engine_to_install() {
    let got = step(3, Some("Write it."), &[absent(Engine::Ruff)]);
    assert_eq!(got, "install ruff (or run without those rules)");
}

#[test]
fn exit_3_names_two_engines_in_the_order_given() {
    assert_eq!(
        step(3, None, &[absent(Engine::SwiftLint), absent(Engine::AstGrep)]),
        "install swiftlint, ast-grep (or run without those rules)"
    );
}

#[test]
fn exit_3_with_no_entries_speaks_of_the_engines_not_available() {
    assert_eq!(
        step(3, None, &[]),
        "install the engines that are not available (or run without those rules)"
    );
}

#[test]
fn exit_3_with_only_ting_says_its_checks_are_not_available_yet() {
    assert_eq!(
        step(3, None, &[entry(Engine::Tessera, "its checks are not defined yet", Some(Other))]),
        "Ting's checks are not available yet (run without those rules)"
    );
}

#[test]
fn exit_3_with_ting_first_installs_the_others_and_says_ting_is_not_available_yet() {
    assert_eq!(
        step(3, None, &[absent(Engine::Tessera), absent(Engine::Ruff)]),
        "install ruff; Ting's checks are not available yet (or run without those rules)"
    );
}

#[test]
fn exit_3_with_ting_in_the_middle_keeps_the_others_in_the_order_given() {
    assert_eq!(
        step(3, None, &[absent(Engine::Ruff), absent(Engine::Tessera), absent(Engine::Clippy)]),
        "install ruff, clippy; Ting's checks are not available yet (or run without those rules)"
    );
}

#[test]
fn next_step_missing_engine_and_unknown_check_combine_into_one_next_step() {
    assert_eq!(
        step(3, None, &[entry(Engine::Ruff, UNKNOWN_WHY, Some(UnknownCheck)), absent(Engine::SwiftLint)]),
        "install swiftlint; ruff: ruff 0.6.9 does not know the check `F999`: Unknown rule selector `F999` in `select` from the CLI (or run without those rules)"
    );
}

#[test]
fn exit_3_names_the_same_cause_once() {
    assert_eq!(
        step(3, None, &[entry(Engine::Clippy, CARGO_WHY, Some(NoCargoProject)), entry(Engine::Clippy, CARGO_WHY, Some(NoCargoProject))]),
        "clippy: no Cargo.toml at or above the rule file's folder, so put the rule file inside the Cargo project it checks (or run without those rules)"
    );
}

#[test]
fn exit_3_puts_install_then_causes_then_ting() {
    let entries = [absent(Engine::Tessera), entry(Engine::Clippy, "boom", Some(Other)), absent(Engine::Ruff), absent(Engine::Ruff)];
    assert_eq!(
        step(3, None, &entries),
        "install ruff; clippy: boom; Ting's checks are not available yet (or run without those rules)"
    );
}

#[test]
fn exit_3_installs_only_for_an_engine_not_on_path() {
    let rows = [
        (Engine::Clippy, "clippy-driver not found on PATH", Some(EngineNotOnPath), "install clippy (or run without those rules)"),
        (Engine::Ruff, "the engine's own program is missing", Some(EngineNotOnPath), "install ruff (or run without those rules)"),
        (Engine::Clippy, "cargo not found on PATH", Some(HelperNotOnPath), "clippy: cargo not found on PATH (or run without those rules)"),
        (Engine::Ruff, "ruff not found on PATH", Some(HelperNotOnPath), "ruff: ruff not found on PATH (or run without those rules)"),
        (Engine::Ruff, "ruff not found on PATH", None, "ruff: ruff not found on PATH (or run without those rules)"),
        (
            Engine::Ruff,
            UNKNOWN_WHY,
            Some(UnknownCheck),
            "ruff: ruff 0.6.9 does not know the check `F999`: Unknown rule selector `F999` in `select` from the CLI (or run without those rules)",
        ),
        (
            Engine::Clippy,
            CARGO_WHY,
            Some(NoCargoProject),
            "clippy: no Cargo.toml at or above the rule file's folder, so put the rule file inside the Cargo project it checks (or run without those rules)",
        ),
        (
            Engine::Clippy,
            "no Cargo.toml in /work/app or any folder above it",
            Some(NoCargoProject),
            "clippy: no Cargo.toml in /work/app or any folder above it, so put the rule file inside the Cargo project it checks (or run without those rules)",
        ),
        (Engine::Clippy, "boom", Some(Other), "clippy: boom (or run without those rules)"),
    ];
    let wrong: Vec<String> = rows
        .into_iter()
        .filter_map(|(engine, why, cause, want)| {
            let got = step(3, None, &[entry(engine, why, cause)]);
            (got != want).then(|| format!("{engine:?} {why} {cause:?}:\n  got:  {got}\n  want: {want}"))
        })
        .collect();
    assert!(wrong.is_empty(), "rows wrong:\n{}", wrong.join("\n"));
}

#[test]
fn exit_4_raises_the_security_findings() {
    assert_eq!(
        step(4, Some("Write it."), &[absent(Engine::Ruff)]),
        "raise the security findings with their owner; work goes on"
    );
}

#[test]
fn exit_5_gives_the_base_fix_else_points_at_the_engine_output() {
    let base_fix = "see the engine output above; --added-lines checks the change without running the base";
    assert_eq!(step(5, Some(base_fix), &[absent(Engine::Ruff)]), base_fix);
    assert_eq!(step(5, None, &[absent(Engine::Ruff)]), "see the engine output above");
}

#[test]
fn unknown_codes_point_at_the_output() {
    assert_eq!(step(7, Some("Write it."), &[absent(Engine::Ruff)]), "see the output above");
    assert_eq!(step(255, None, &[]), "see the output above");
}

#[test]
fn next_step_exit_6_names_the_rule_file() {
    let (entry, cause) = absent(Engine::Ruff);
    assert_eq!(
        next_step(6, Some("Write it."), Path::new("team/rules/tao.toml"), &[(&entry, cause)], false, false),
        "fix the paths of each rule that covers nothing above, or remove it from team/rules/tao.toml"
    );
}

#[test]
fn next_step_exit_6_under_json_names_covers_nothing_and_the_rule_file() {
    let (entry, cause) = absent(Engine::Ruff);
    assert_eq!(
        next_step(6, Some("Write it."), Path::new("team/rules/tao.toml"), &[(&entry, cause)], true, false),
        "fix the paths of each rule in covers_nothing, or remove it from team/rules/tao.toml"
    );
}
