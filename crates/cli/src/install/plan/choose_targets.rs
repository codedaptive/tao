use std::io;

use engines::HOME_VAR;

use crate::{Harness, InstallArgs};

pub(crate) fn choose_targets(
    args: &InstallArgs,
    detected: &[Harness],
    interactive: bool,
    pick: &mut dyn FnMut(&[Harness]) -> io::Result<Vec<Harness>>,
) -> io::Result<(Vec<Harness>, Vec<String>)> {
    if let Some(targets) = &args.targets {
        return Ok(named_targets(targets, detected));
    }
    if detected.is_empty() {
        let folders: Vec<&str> = Harness::ALL.iter().map(|harness| harness.folder()).collect();
        let note = format!("no harness found (looked for {} in {HOME_VAR}); no skill wired", folders.join(", "));
        return Ok((Vec::new(), vec![note]));
    }
    if args.yes {
        return Ok((detected.to_vec(), Vec::new()));
    }
    if interactive {
        return Ok((pick(detected)?, Vec::new()));
    }
    let names: Vec<&str> = detected.iter().map(|harness| harness.name()).collect();
    let note = format!(
        "no terminal to ask which harnesses to wire, so none was; to wire them, run cctao install --target {} -y",
        names.join(",")
    );
    Ok((Vec::new(), vec![note]))
}

/// The `--target` harnesses that are detected, in order and deduped, and a note for each that is not.
fn named_targets(targets: &[Harness], detected: &[Harness]) -> (Vec<Harness>, Vec<String>) {
    let mut chosen = Vec::new();
    let mut notes = Vec::new();
    for &harness in targets {
        if !detected.contains(&harness) {
            let note = format!("{} not found (no {} folder in {HOME_VAR}); not wired", harness.name(), harness.folder());
            if !notes.contains(&note) {
                notes.push(note);
            }
        } else if !chosen.contains(&harness) {
            chosen.push(harness);
        }
    }
    (chosen, notes)
}
