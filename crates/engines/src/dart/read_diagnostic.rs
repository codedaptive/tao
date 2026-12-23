use super::{Diagnostic, fields_of};

pub(crate) fn read_diagnostic(line: &str) -> Option<Diagnostic> {
    let [_, _, code, path, number, col, _, what]: [String; 8] = fields_of(line).try_into().ok()?;
    Some(Diagnostic { code, path, number: number.parse().ok()?, col: col.parse().ok()?, what })
}
