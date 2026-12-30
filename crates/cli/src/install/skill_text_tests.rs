// codechi:test zut
//! ZUT for skill_text.rs: front matter, commands, exit codes and the tokens-saved section by its tokens; no codeteam
//! name, no ask and no puffery.

use super::SKILL_TEXT;

#[test]
fn front_matter_names_the_skill_and_describes_it_on_one_line() {
    let mut lines = SKILL_TEXT.lines();
    assert_eq!(lines.next(), Some("---"));
    assert_eq!(lines.next(), Some("name: cctao"));
    assert!(lines.next().is_some_and(|line| line.starts_with("description: ") && line.len() > 13));
    assert_eq!(lines.next(), Some("---"));
}

#[test]
fn teaches_the_commands_as_cctao() {
    for token in [
        "`cctao check [--base <rev> [--added-lines]]",
        "`cctao rules",
        "tao.toml",
        "`cctao config relocate`",
        "- `cctao stats [--since <period>] [--json]`: ",
        "- `cctao import ruff [--dry-run | --restore]`: ",
    ] {
        assert!(SKILL_TEXT.contains(token), "{token}");
    }
}

#[test]
fn teaches_rules_loosened_and_its_three_exits() {
    let start = SKILL_TEXT.find("- `cctao rules --loosened --base <rev>`: ");
    let rest = start.map_or("", |i| &SKILL_TEXT[i + 2..]);
    let end = rest.find("\n- ").into_iter().chain(rest.find("\n\n")).min().unwrap_or(rest.len());
    let bullet = rest[..end].split_whitespace().collect::<Vec<_>>().join(" ");
    for token in ["exit 0 nothing", "1 something loosened", "2 a bad --base or rule file"] {
        assert!(bullet.contains(token), "{token}: {bullet}");
    }
}

#[test]
fn does_not_advertise_a_short_name() {
    assert!(!SKILL_TEXT.contains("short name"));
}

#[test]
fn gives_every_exit_code() {
    for code in ["- 0: ", "- 1: ", "- 2: ", "- 3: ", "- 4: ", "- 5: ", "- 6: "] {
        assert!(SKILL_TEXT.contains(code), "{code}");
    }
    assert!(SKILL_TEXT.contains("1: a quality error finding refuses"));
    assert!(SKILL_TEXT.contains("3: a rule could not run because its engine, or what the rule needs, is not available"));
    assert!(SKILL_TEXT.contains("put the rule file inside the Cargo project it checks"));
    assert!(SKILL_TEXT.contains("4: security error findings only"));
    assert!(SKILL_TEXT.contains("5: an engine failed"));
    assert!(SKILL_TEXT.contains("6: a rule of the repository's own covers nothing"));
}

#[test]
fn says_cctao_does_not_run_ting_yet() {
    assert!(SKILL_TEXT.contains("cctao does not run Ting yet"));
    assert!(!SKILL_TEXT.contains("Tessera"));
    assert!(!SKILL_TEXT.contains("changes nothing"));
}

#[test]
fn tokens_saved_names_what_an_agent_acts_on() {
    assert!(SKILL_TEXT.lines().any(|line| line == "## Tokens saved"));
    assert!(SKILL_TEXT.lines().any(|line| line
        == "`[cctao] tokens saved ≈ N (P%) — this output ≈ X tok vs the raw output of K engine run(s) ≈ B tok (estimate)`"));
    for token in [
        "off by default",
        "`CCTAO_TOKENS_SAVED=1`",
        "`savings_line = true` in `~/.code-chi/cctao.toml`",
        "`savings_line = true` in `~/.config/cctao/config.toml`",
        "`saved`",
        "`~/.local/state/cctao/savings.jsonl`",
        "`cctao stats` sums the estimates",
        "`CCTAO_SESSION` set to a plain file name",
    ] {
        assert!(SKILL_TEXT.contains(token), "{token}");
    }
}

#[test]
fn asks_the_agent_for_nothing_and_says_nothing_it_must_not() {
    let lower = SKILL_TEXT.to_lowercase();
    for word in [
        "codeteam_session", "tell the user", "your reply", "your cctao calls", "its ask", "honest", "genuinely",
        "seamless", "robust", "powerful", "blazing", "game-changing",
    ] {
        assert!(!lower.contains(word), "{word}");
    }
}

#[test]
fn says_not_available_is_never_clean() {
    assert!(SKILL_TEXT.contains("\"Not available\" is never \"clean\""));
}
