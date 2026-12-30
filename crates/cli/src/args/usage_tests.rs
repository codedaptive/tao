// codechi:test zut
//! ZUT for usage.rs: command, rule-file, no-short-name, no-link, state and exit-code help as whole lines; the
//! loosened exits and the savings paragraph by their tokens; no codeteam name, no ask and no puffery.

use super::command_help::STATE_FOLDER;
use super::USAGE;

fn has_line(line: &str) -> bool {
    USAGE.lines().any(|l| l == line)
}

#[test]
fn has_the_check_line() {
    assert!(has_line(
        "cctao check [--rules <path>] [--base <rev> [--added-lines]] [--kind quality|security] [--json] [<path>...]"
    ));
}

#[test]
fn has_the_rules_line() {
    assert!(has_line("cctao rules [--rules <path>] [--json]"));
}

#[test]
fn has_the_loosened_line_right_after_the_rules_line() {
    let lines: Vec<&str> = USAGE.lines().collect();
    let rules = lines.iter().position(|l| *l == "cctao rules [--rules <path>] [--json]");
    assert_eq!(
        rules.and_then(|i| lines.get(i + 1)).copied(),
        Some("cctao rules --loosened --base <rev> [--rules <path>] [--json]")
    );
}

#[test]
fn gives_the_loosened_exit_codes_after_the_check_exits() {
    let lines: Vec<&str> = USAGE.lines().collect();
    let precedence = lines.iter().position(|l| l.starts_with("The first that applies wins"));
    let line = precedence.and_then(|i| lines.get(i + 1)).copied().unwrap_or("");
    assert!(line.starts_with("cctao rules --loosened exits "), "{line}");
    for token in ["0 when nothing loosened", "1 when something did", "2 for a bad --base or rule file"] {
        assert!(line.contains(token), "{token}: {line}");
    }
}

#[test]
fn has_the_baseline_line() {
    assert!(has_line("cctao baseline test [--set <name@version>] [--json]"));
}

#[test]
fn has_the_help_and_version_lines() {
    assert!(has_line("cctao help"));
    assert!(has_line("cctao --version"));
}

#[test]
fn has_the_install_line() {
    assert!(has_line(
        "cctao install [--no-place] [--target claude,codex,grok] [--mode skill] [--location local] [-y]"
    ));
    assert!(!USAGE.contains("--short-name"));
}

#[test]
fn has_the_uninstall_line() {
    assert!(has_line("cctao uninstall"));
}

#[test]
fn the_state_folder_note_is_a_whole_line() {
    assert!(has_line(STATE_FOLDER));
}

#[test]
fn has_the_state_lines_the_folders_and_the_bound() {
    assert!(has_line("cctao state [--json]"));
    assert!(has_line("cctao state off|on"));
    for token in ["~/.local/state/cctao", "~/.config/cctao/config.toml", "state = false", "state = true", "the local findings log"] {
        assert!(USAGE.lines().any(|line| line.contains(token)), "{token}");
    }
    assert!(has_line("A config.toml, or a folder on its way, that is not a plain file or folder is refused: exit 2, nothing written."));
    assert!(has_line("Each log holds at most 16 MiB, one older file kept; keys files unchanged for 30 days are removed."));
}

#[test]
fn no_link_is_described() {
    assert!(!USAGE.contains("link"));
}

#[test]
fn says_where_the_rule_file_comes_from() {
    assert!(USAGE.lines().any(|line| line.contains("--rules <path>") && line.contains("tao.toml")));
}

#[test]
fn has_the_stats_line_right_after_the_state_off_on_line() {
    let lines: Vec<&str> = USAGE.lines().collect();
    let state = lines.iter().position(|l| *l == "cctao state off|on");
    assert_eq!(state.and_then(|i| lines.get(i + 1)).copied(), Some("cctao stats [--since <period>] [--json]"));
}

#[test]
fn names_the_config_relocation_command() {
    assert!(has_line("cctao config relocate"));
}

#[test]
fn names_the_import_ruff_command() {
    assert!(USAGE.lines().any(|line| line.starts_with("cctao import ruff")));
}

#[test]
fn savings_paragraph_names_what_a_person_acts_on() {
    assert!(has_line(
        "[cctao] tokens saved ≈ N (P%) — this output ≈ X tok vs the raw output of K engine run(s) ≈ B tok (estimate)"
    ));
    for token in [
        "(characters / 4)",
        "upper bound",
        "off by default",
        "CCTAO_TOKENS_SAVED=1",
        "CCTAO_TOKENS_SAVED=0",
        "savings_line = true in ~/.code-chi/cctao.toml",
        "savings_line = true in ~/.config/cctao/config.toml",
        "JSON saved object is always there",
        "~/.local/state/cctao/savings.jsonl",
        "cctao stats sums it",
        "CCTAO_SESSION set to a plain file name (not empty; no /, \\, :, NUL or ..)",
        "once per session",
        "~/.local/state/cctao/sessions/<CCTAO_SESSION>.keys",
    ] {
        assert!(USAGE.lines().any(|line| line.contains(token)), "{token}");
    }
}

#[test]
fn says_nothing_it_must_not() {
    let lower = USAGE.to_lowercase();
    for word in [
        "codeteam_session", "tell the user", "its ask", "honest", "genuinely", "seamless", "robust", "powerful",
        "blazing", "game-changing",
    ] {
        assert!(!lower.contains(word), "{word}");
    }
}

#[test]
fn lists_exit_6_and_the_exit_precedence() {
    assert!(has_line("6  a rule of the repository's own covers nothing"));
    assert!(has_line("The first that applies wins, in this order: 2, 1, 5, 3, 4, 6, 0."));
}

#[test]
fn ends_with_a_newline() {
    assert!(USAGE.ends_with('\n'));
}
