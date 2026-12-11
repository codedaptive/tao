//! `import_preview_text`: what `cctao import ruff --dry-run` prints, the writes, the rename or cut, the settings
//! files not read and the settings not carried, without changing anything (SPEC-engine-settings, 2).

use crate::ruff_import::pyproject::CutPiece;
use crate::ruff_import::settings::RuleFileEdit;
use std::path::{Path, PathBuf};

/// The preview, each line ending in a newline, in this order:
/// - `would add to <rule file>:`, then per addition of `edit.added` `  <what>:` and its lines;
/// - `would write <tao-ruff.toml>:` and its text, when `tao_ruff` is Some;
/// - `would rename <from> to <to>` when `renamed` is Some, or `would cut from <pyproject> into <to>:` then per piece
///   `  at byte <offset>:` and its bytes, when `cut` is Some;
/// - `not read: <path> (ruff reads <settings> first)` per path of `not_read`, the settings file found first;
/// - `not carried (no imported rule's check covers it): <entry>` per entry of `not_carried`;
/// - `nothing was changed (--dry-run)`.
///
/// Quoted text is indented four spaces; an empty line of it stays empty, so no line ends in spaces.
pub(crate) fn import_preview_text(
    rule_file: &Path,
    edit: &RuleFileEdit,
    tao_ruff: Option<(&Path, &str)>,
    renamed: Option<(&Path, &Path)>,
    cut: Option<(&Path, &Path, &[CutPiece])>,
    not_read: (&Path, &[PathBuf]),
    not_carried: &[String],
) -> String {
    let mut out = format!("would add to {}:\n", rule_file.display());
    for (what, lines) in &edit.added {
        out.push_str(&format!("  {what}:\n"));
        out.push_str(&indented(lines));
    }
    if let Some((file, text)) = tao_ruff {
        out.push_str(&format!("would write {}:\n", file.display()));
        out.push_str(&indented(text));
    }
    if let Some((from, to)) = renamed {
        out.push_str(&format!("would rename {} to {}\n", from.display(), to.display()));
    }
    if let Some((pyproject, to, pieces)) = cut {
        out.push_str(&format!("would cut from {} into {}:\n", pyproject.display(), to.display()));
        for piece in pieces {
            out.push_str(&format!("  at byte {}:\n", piece.offset));
            out.push_str(&indented(&piece.bytes));
        }
    }
    let (settings, others) = not_read;
    for file in others {
        out.push_str(&format!("not read: {} (ruff reads {} first)\n", file.display(), settings.display()));
    }
    for entry in not_carried {
        out.push_str(&format!("not carried (no imported rule's check covers it): {entry}\n"));
    }
    out.push_str("nothing was changed (--dry-run)\n");
    out
}

/// Each line of `text` indented four spaces and ending in a newline; an empty line stays empty.
fn indented(text: &str) -> String {
    text.lines().map(|line| if line.is_empty() { "\n".to_string() } else { format!("    {line}\n") }).collect()
}
