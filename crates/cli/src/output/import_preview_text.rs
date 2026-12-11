use crate::ruff_import::pyproject::CutPiece;
use crate::ruff_import::settings::RuleFileEdit;
use std::path::Path;

pub(crate) fn import_preview_text(
    rule_file: &Path,
    edit: &RuleFileEdit,
    tao_ruff: Option<(&Path, &str)>,
    renamed: Option<(&Path, &Path)>,
    cut: Option<(&Path, &Path, &[CutPiece])>,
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
