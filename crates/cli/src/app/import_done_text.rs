//! `import_done_text`: what `cctao import ruff` prints once the import is written.

use super::import_plan::ImportPlan;
use std::path::Path;

/// One line each, ending in a newline:
/// - `imported <settings> into <rules>: added <ids>` (`added no rules` when none is new), then
///   `; params added to <ids>` for the existing rules that gained params and `; config added to <ids>` for those
///   that gained `config`; ids are joined by `, `;
/// - `wrote <tao-ruff.toml>` when it was written, then `run without the kept settings in <tao-ruff.toml>: <ids>`
///   when any of the rule file's ruff rules will not name it in `config`;
/// - `renamed <settings> to <old>`, or `cut the [tool.ruff] tables of <pyproject.toml> into <old>`;
/// - `not read: <path> (ruff reads <settings> first)` per other settings file left in the settings file's folder;
/// - `not carried (no imported rule's check covers it): <entry>` per silencer entry no selector covers;
/// - `recorded in <imports>; cctao import ruff --restore puts the settings back`.
pub(crate) fn import_done_text(plan: &ImportPlan, imports: &Path) -> String {
    let (settings, old) = (plan.settings.display(), plan.old.display());
    let added: Vec<&str> = plan.planned.new_rules.iter().map(|rule| rule.id.as_str()).collect();
    let added = if added.is_empty() { "no rules".to_string() } else { added.join(", ") };
    let mut out = format!("imported {settings} into {}: added {added}", plan.rules.display());
    let gains = &plan.planned.gains;
    let params: Vec<&str> = gains
        .iter()
        .filter(|gain| !gain.ignore.is_empty() || !gain.per_file_ignores.is_empty())
        .map(|gain| gain.id.as_str())
        .collect();
    let config: Vec<&str> = gains.iter().filter(|gain| gain.config.is_some()).map(|gain| gain.id.as_str()).collect();
    for (what, ids) in [("params", params), ("config", config)] {
        if !ids.is_empty() {
            out.push_str(&format!("; {what} added to {}", ids.join(", ")));
        }
    }
    out.push('\n');
    if let Some((file, _)) = &plan.tao_ruff {
        out.push_str(&format!("wrote {}\n", file.display()));
        let without = &plan.planned.without_config;
        if !without.is_empty() {
            out.push_str(&format!("run without the kept settings in {}: {}\n", file.display(), without.join(", ")));
        }
    }
    out.push_str(&match plan.cut {
        None => format!("renamed {settings} to {old}\n"),
        Some(_) => format!("cut the [tool.ruff] tables of {settings} into {old}\n"),
    });
    for file in &plan.not_read {
        out.push_str(&format!("not read: {} (ruff reads {settings} first)\n", file.display()));
    }
    for entry in &plan.planned.not_carried {
        out.push_str(&format!("not carried (no imported rule's check covers it): {entry}\n"));
    }
    out.push_str(&format!("recorded in {}; cctao import ruff --restore puts the settings back\n", imports.display()));
    out
}
