// codechi:test zut

use std::io::{self, BufRead, Read, Write};

use super::pick_harnesses;
use crate::Harness;

const BOTH: [Harness; 2] = [Harness::Claude, Harness::Grok];
const PROMPT: &str = "Wire the cctao skill into which harnesses?\n  1. claude\n  2. grok\n\
                      Numbers or names, separated by commas; all; or Enter for none: ";

fn answer(detected: &[Harness], input: &str) -> (Vec<Harness>, String) {
    let mut out = Vec::new();
    let chosen = pick_harnesses(detected, &mut input.as_bytes(), &mut out).unwrap();
    (chosen, String::from_utf8(out).unwrap())
}

struct Unreadable;

impl Read for Unreadable {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::ErrorKind::PermissionDenied.into())
    }
}

impl BufRead for Unreadable {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        Err(io::ErrorKind::PermissionDenied.into())
    }

    fn consume(&mut self, _: usize) {}

    fn read_line(&mut self, answer: &mut String) -> io::Result<usize> {
        answer.push_str("all");
        Err(io::ErrorKind::PermissionDenied.into())
    }
}

#[test]
fn an_unreadable_answer_wires_nothing_without_a_note() {
    let mut out = Vec::new();
    let chosen = pick_harnesses(&BOTH, &mut Unreadable, &mut out).unwrap();
    assert_eq!(chosen, vec![], "read failed");
    assert_eq!(out, PROMPT.as_bytes(), "read failed");
}

struct PromptOut {
    limit: usize,
    fail_flush: bool,
    written: Vec<u8>,
}

impl Write for PromptOut {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.written.len() >= self.limit {
            return Err(io::Error::other("disk full"));
        }
        self.written.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.fail_flush { Err(io::Error::other("disk full")) } else { Ok(()) }
    }
}

#[test]
fn prompt_write_or_flush_failure_is_returned() {
    for (case, limit, fail_flush, input, expected) in [
        ("fail_write=true", 0, false, "all\n", ""),
        ("fail_write=false", usize::MAX, true, "all\n", PROMPT),
        ("invalid token write", PROMPT.len(), false, "vscode\n", PROMPT),
    ] {
        let mut out = PromptOut { limit, fail_flush, written: Vec::new() };
        let error = pick_harnesses(&BOTH, &mut input.as_bytes(), &mut out).unwrap_err();
        assert_eq!(error.to_string(), "disk full", "{case}");
        assert_eq!(out.written, expected.as_bytes(), "{case}");
    }
}

#[test]
fn the_prompt_numbers_the_detected_harnesses_from_one() {
    assert_eq!(answer(&BOTH, "\n").1, PROMPT);
}

#[test]
fn an_empty_answer_or_end_of_input_is_none() {
    assert_eq!(answer(&BOTH, "\n").0, vec![]);
    assert_eq!(answer(&BOTH, "   \n").0, vec![]);
    assert_eq!(answer(&BOTH, "").0, vec![]);
}

#[test]
fn all_is_every_detected_harness() {
    assert_eq!(answer(&BOTH, "all\n").0, BOTH.to_vec());
}

#[test]
fn numbers_pick_by_position() {
    assert_eq!(answer(&BOTH, "2\n").0, vec![Harness::Grok]);
    assert_eq!(answer(&BOTH, "2, 1\n").0, vec![Harness::Grok, Harness::Claude]);
}

#[test]
fn names_and_numbers_mix_and_repeats_count_once() {
    assert_eq!(answer(&BOTH, "grok,1,2,claude\n").0, vec![Harness::Grok, Harness::Claude]);
}

#[test]
fn a_bad_token_is_none_and_names_the_token() {
    for (input, token) in [("3\n", "3"), ("0\n", "0"), ("1,vscode\n", "vscode"), ("codex\n", "codex"), ("1,\n", "")] {
        let (chosen, out) = answer(&BOTH, input);
        assert_eq!(chosen, vec![], "{input:?}");
        assert_eq!(
            out,
            format!("{PROMPT}'{token}' is not one of the choices; no harness wired\n"),
            "{input:?}"
        );
    }
}
