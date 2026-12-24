// codechi:test zut

use super::choose_targets;
use crate::{Harness, InstallArgs};

const BOTH: [Harness; 2] = [Harness::Claude, Harness::Grok];

fn never(_: &[Harness]) -> std::io::Result<Vec<Harness>> {
    panic!("the picker must not be asked")
}

#[test]
fn targets_keep_the_detected_ones_in_order_deduped() {
    for (case, targets, yes, expected) in [
        (
            "detected in order",
            vec![Harness::Grok, Harness::Claude, Harness::Grok],
            true,
            vec![Harness::Grok, Harness::Claude],
        ),
        ("empty interactive targets", vec![], false, vec![]),
    ] {
        let args = InstallArgs { targets: Some(targets), yes, ..Default::default() };
        assert_eq!(choose_targets(&args, &BOTH, true, &mut never).unwrap(), (expected, vec![]), "{case}");
    }
}

#[test]
fn an_undetected_target_is_noted_by_name_and_not_wired() {
    for (case, targets, expected) in [
        ("one missing", vec![Harness::Codex, Harness::Claude], vec![Harness::Claude]),
        ("repeated missing Codex", vec![Harness::Codex, Harness::Codex], vec![]),
    ] {
        let args = InstallArgs { targets: Some(targets), ..Default::default() };
        let (chosen, notes) = choose_targets(&args, &BOTH, false, &mut never).unwrap();
        assert_eq!(chosen, expected, "{case}");
        assert_eq!(notes, vec![format!("codex not found (no .codex folder in {}); not wired", engines::HOME_VAR)], "{case}");
    }
}

#[test]
fn yes_wires_every_detected_harness() {
    let args = InstallArgs { yes: true, ..Default::default() };
    assert_eq!(choose_targets(&args, &BOTH, true, &mut never).unwrap(), (BOTH.to_vec(), vec![]));
}

#[test]
fn at_a_terminal_the_picker_gets_the_detected_list_and_its_answer_is_used() {
    let mut asked = Vec::new();
    let mut pick = |choices: &[Harness]| {
        asked.push(choices.to_vec());
        Ok(vec![Harness::Grok])
    };
    let (chosen, notes) = choose_targets(&InstallArgs::default(), &BOTH, true, &mut pick).unwrap();
    assert_eq!(chosen, vec![Harness::Grok]);
    assert!(notes.is_empty());
    assert_eq!(asked, vec![BOTH.to_vec()]);
    let error = choose_targets(&InstallArgs::default(), &BOTH, true, &mut |_| {
        Err(std::io::Error::other("disk full"))
    }).unwrap_err();
    assert_eq!(error.to_string(), "disk full");
}

#[test]
fn no_terminal_and_no_yes_wires_nothing_and_says_how() {
    let (chosen, notes) = choose_targets(&InstallArgs::default(), &BOTH, false, &mut never).unwrap();
    assert!(chosen.is_empty());
    assert_eq!(
        notes,
        vec!["no terminal to ask which harnesses to wire, so none was; to wire them, run cctao install \
              --target claude,grok -y"
            .to_string()]
    );
}

#[test]
fn nothing_detected_names_the_folders_looked_for_and_asks_no_one() {
    let (chosen, notes) = choose_targets(&InstallArgs::default(), &[], true, &mut never).unwrap();
    assert!(chosen.is_empty());
    let want = if cfg!(windows) {
        "no harness found (looked for .claude, .codex, .grok in USERPROFILE); no skill wired"
    } else {
        "no harness found (looked for .claude, .codex, .grok in HOME); no skill wired"
    };
    assert_eq!(notes, vec![want]);
}
