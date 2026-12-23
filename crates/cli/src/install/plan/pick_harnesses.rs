use std::io::{self, BufRead, Write};

use crate::Harness;

pub(crate) fn pick_harnesses(
    detected: &[Harness],
    input: &mut dyn BufRead,
    out: &mut dyn Write,
) -> io::Result<Vec<Harness>> {
    writeln!(out, "Wire the cctao skill into which harnesses?")?;
    for (number, harness) in detected.iter().enumerate() {
        writeln!(out, "  {}. {}", number + 1, harness.name())?;
    }
    write!(out, "Numbers or names, separated by commas; all; or Enter for none: ")?;
    out.flush()?;
    let mut answer = String::new();
    if input.read_line(&mut answer).is_err() {
        return Ok(Vec::new());
    }
    let answer = answer.trim();
    if answer.is_empty() {
        return Ok(Vec::new());
    }
    if answer == "all" {
        return Ok(detected.to_vec());
    }
    let mut chosen = Vec::new();
    for token in answer.split(',').map(str::trim) {
        let Some(harness) = choice(detected, token) else {
            writeln!(out, "'{token}' is not one of the choices; no harness wired")?;
            return Ok(Vec::new());
        };
        if !chosen.contains(&harness) {
            chosen.push(harness);
        }
    }
    Ok(chosen)
}

/// The detected harness `token` names, by its number from 1 or by its name.
fn choice(detected: &[Harness], token: &str) -> Option<Harness> {
    match token.parse::<usize>() {
        Ok(number) => detected.get(number.checked_sub(1)?).copied(),
        Err(_) => Harness::from_name(token).filter(|harness| detected.contains(harness)),
    }
}
