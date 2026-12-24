use crate::entry::Entry;
use ports::Cmd;
use rules::Engine;
use std::ffi::OsString;

pub(crate) fn union_operands(entry: &Entry, runs: &[(Cmd, usize)]) -> Option<Vec<OsString>> {
    if !matches!(entry.engine, Engine::Markdownlint | Engine::SwiftLint) {
        return None;
    }
    let mut operands: Vec<_> = runs.iter().flat_map(|(cmd, at)| &cmd.args[at + 1..]).cloned().collect();
    operands.sort_unstable();
    operands.dedup();
    Some(operands)
}
