//! `import_record_of`: the line `imports.jsonl` gains for an import (SPEC-engine-settings, 2: the record).

use super::import_hash::import_hash;
use super::import_plan::ImportPlan;
use crate::home_files::{utc_rfc3339, ImportRecord, WrittenFile};
use std::path::Path;

/// The record of `plan` run at `now`: its time (`utc_rfc3339`), the repository top, the rule file, the settings
/// file, the `.old` name as `renamed` (no cut) or `cut_to` (with the cut pieces), and in `written` each file the
/// import writes with the `import_hash` of the bytes it writes: the rule file's edited text, `tao-ruff.toml` when
/// written, and for a cut `pyproject.toml.ruff.old` (the pieces joined) and pyproject.toml's kept text.
pub(crate) fn import_record_of(plan: &ImportPlan, now: u64) -> ImportRecord {
    let shown = |path: &Path| path.display().to_string();
    let written_file = |path: &Path, text: &str| WrittenFile { path: shown(path), hash: import_hash(text.as_bytes()) };
    let mut written = vec![written_file(&plan.rules, &plan.edit.text)];
    if let Some((file, text)) = &plan.tao_ruff {
        written.push(written_file(file, text));
    }
    if let Some(cut) = &plan.cut {
        let pieces: String = cut.pieces.iter().map(|piece| piece.bytes.as_str()).collect();
        written.push(written_file(&plan.old, &pieces));
        written.push(written_file(&plan.settings, &cut.kept));
    }
    let old = Some(shown(&plan.old));
    ImportRecord {
        time: utc_rfc3339(now),
        folder: shown(&plan.top),
        rules: shown(&plan.rules),
        settings: shown(&plan.settings),
        renamed: if plan.cut.is_none() { old.clone() } else { None },
        cut_to: if plan.cut.is_some() { old } else { None },
        cut: plan.cut.as_ref().map_or_else(Vec::new, |cut| cut.pieces.clone()),
        written,
    }
}
