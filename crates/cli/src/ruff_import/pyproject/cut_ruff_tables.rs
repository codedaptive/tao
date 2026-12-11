//! pyproject.toml's `[tool.ruff]` and `[tool.ruff.*]` tables cut out byte for byte (SPEC-engine-settings, 2: the
//! project's file), checked by parsing before and after.

use super::cut_piece::CutPiece;
use super::header_line::HeaderLine;
use super::header_lines::header_lines;
use super::ruff_cut::RuffCut;
use toml::{Table, Value};

/// The text's ruff tables cut out: Ok(None) when it holds no `tool.ruff`. A table's span runs from its header line
/// to the next header line's lead (the comment lines directly above that header stay with it); a run of ruff tables
/// with no other table between them is one piece. Err, in one line, when the text does not parse or the cut does
/// not leave exactly the other settings and hold exactly the ruff ones (ruff settings by dotted keys or inline
/// under `[tool]`, or a line inside a value taken for a header).
pub(crate) fn cut_ruff_tables(text: &str) -> Result<Option<RuffCut>, String> {
    let original = parse(text, "the text")?;
    let Some(ruff) = ruff_of(&original) else { return Ok(None) };
    let headers = header_lines(text);
    let pieces = pieces(text, &headers);
    let mut kept = String::new();
    let mut from = 0;
    for piece in &pieces {
        kept.push_str(&text[from..piece.offset]);
        from = piece.offset + piece.bytes.len();
    }
    kept.push_str(&text[from..]);
    let left = parse(&kept, "the text left after the cut")?;
    if ruff_of(&left).is_some() {
        return Err("ruff settings are given outside [tool.ruff] tables (dotted keys or inline under [tool]); \
                    move them into [tool.ruff] tables"
            .to_string());
    }
    if others(left) != others(original.clone()) {
        return Err("cutting the [tool.ruff] tables would change other settings".to_string());
    }
    let cut: String = pieces.iter().map(|piece| piece.bytes.as_str()).collect();
    if ruff_of(&parse(&cut, "the cut tables")?) != Some(ruff) {
        return Err("the cut tables do not hold the same [tool.ruff] settings as the text".to_string());
    }
    Ok(Some(RuffCut { kept, pieces }))
}

/// One piece per run of consecutive ruff header lines.
fn pieces(text: &str, headers: &[HeaderLine]) -> Vec<CutPiece> {
    let mut pieces = Vec::new();
    let mut index = 0;
    while index < headers.len() {
        if !is_ruff(&headers[index]) {
            index += 1;
            continue;
        }
        let first = index;
        while index < headers.len() && is_ruff(&headers[index]) {
            index += 1;
        }
        let offset = headers[first].start;
        let end = headers.get(index).map_or(text.len(), |next| next.lead);
        let after = first.checked_sub(1).map(|before| headers[before].trimmed.clone());
        pieces.push(CutPiece { offset, bytes: text[offset..end].to_string(), after });
    }
    pieces
}

/// `[tool.ruff]` and every `[tool.ruff.*]` table, `[[...]]` included.
fn is_ruff(header: &HeaderLine) -> bool {
    header.path.len() >= 2 && header.path[0] == "tool" && header.path[1] == "ruff"
}

/// The parsed document, or why it does not parse, in one line.
fn parse(text: &str, what: &str) -> Result<Table, String> {
    text.parse::<Table>().map_err(|error| {
        let at = error.span().map_or(String::new(), |span| format!(" at byte {}", span.start));
        format!("{what} does not parse as TOML{at}: {}", error.message().replace('\n', " "))
    })
}

fn ruff_of(document: &Table) -> Option<&Value> {
    document.get("tool")?.as_table()?.get("ruff")
}

/// The document without `tool.ruff`, and without `tool` when that leaves it empty.
fn others(mut document: Table) -> Table {
    if let Some(Value::Table(tool)) = document.get_mut("tool") {
        tool.remove("ruff");
        if tool.is_empty() {
            document.remove("tool");
        }
    }
    document
}
