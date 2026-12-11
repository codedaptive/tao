//! The cut `[tool.ruff]` tables put back into pyproject.toml (SPEC-engine-settings, 3: restore).

use super::cut_piece::CutPiece;
use super::header_lines::header_lines;
use super::put_back::PutBack;

/// The pieces put back into `now`. `exact` (the caller has checked `now` is the text the cut left): each piece goes
/// in at its offset, in ascending order, giving the original byte for byte, and nothing is said. Otherwise each
/// piece, in order, goes after the span of the table whose trimmed header line is its `after`, or, with no
/// `after`, before the first table (with the comment lines directly above it); at the end when there is no such
/// table. A piece put after text not ending in a line ending gets one first, and one after it when text follows
/// it; that ending is CRLF when the text holds one. `said` has one line per piece naming where it went.
pub(crate) fn put_back_ruff_tables(now: &str, pieces: &[CutPiece], exact: bool) -> PutBack {
    let mut text = now.to_string();
    if exact {
        let mut sorted: Vec<&CutPiece> = pieces.iter().collect();
        sorted.sort_by_key(|piece| piece.offset);
        for piece in sorted {
            text.insert_str(piece.offset, &piece.bytes);
        }
        return PutBack { text, said: Vec::new() };
    }
    let mut said = Vec::new();
    for piece in pieces {
        let (at, spot) = place(&text, piece.after.as_deref());
        let name = piece.bytes.lines().next().unwrap_or_default().trim();
        said.push(format!("put {name} back {spot}"));
        insert(&mut text, at, &piece.bytes);
    }
    PutBack { text, said }
}

/// Where a piece whose preceding table was `after` goes in `text`, and how to say it.
fn place(text: &str, after: Option<&str>) -> (usize, String) {
    let headers = header_lines(text);
    let Some(after) = after else {
        return match headers.first() {
            Some(first) => (first.lead, "before the first table".to_string()),
            None => (text.len(), "at the end".to_string()),
        };
    };
    match headers.iter().position(|header| header.trimmed == after) {
        Some(index) => {
            let end = headers.get(index + 1).map_or(text.len(), |next| next.lead);
            (end, format!("after {after}"))
        }
        None => (text.len(), format!("at the end: {after} is gone")),
    }
}

/// `piece` into `text` at `at`, with a line ending before it when the text before does not end in one, and after
/// it when it does not end in one and text follows.
fn insert(text: &mut String, at: usize, piece: &str) {
    let ending = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut bytes = String::new();
    if at > 0 && !text[..at].ends_with('\n') {
        bytes.push_str(ending);
    }
    bytes.push_str(piece);
    if at < text.len() && !piece.ends_with('\n') {
        bytes.push_str(ending);
    }
    text.insert_str(at, &bytes);
}
