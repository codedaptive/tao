//! `import_done_text`: what `cctao import ruff` prints once the import is written.

use super::import_plan::ImportPlan;
use std::path::Path;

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
    for entry in &plan.planned.not_carried {
        out.push_str(&format!("not carried (no imported rule's check covers it): {entry}\n"));
    }
    out.push_str(&format!("recorded in {}; cctao import ruff --restore puts the settings back\n", imports.display()));
    out
}
