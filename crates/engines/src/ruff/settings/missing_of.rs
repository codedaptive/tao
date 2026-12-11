//! `missing_of`: the hits a silenced run printed that a ruff rule's reported findings lack.

use super::{RuffMerge, SilencedHit};
use crate::ruff::{ruff_selects, RUFF_PROJECT};
use crate::covers::covers;
use crate::types::Hit;
use rules::{Finding, RelPath, Rule, SettingsWin};

/// The hits of `silenced` that `rule`'s reported `findings` lack: those whose code its check selects (for
/// `ruff-project`, and no Tao check selects, as its run kept them), in `only` when it is not empty, in a file the
/// rule applies to; a finding holds a hit when path, line, column and message are the same (a `ruff-project`
/// finding's message is ruff's, `ruff_project_fixed` having moved its code to the fix).
pub(crate) fn missing_of(rule: &Rule, findings: &[Finding], silenced: &[(String, Hit)], only: &[RelPath], merge: &RuffMerge) -> Vec<SilencedHit> {
    let project_rule = rule.id == RUFF_PROJECT;
    let taos = |code: &str| merge.tao_checks.iter().any(|check| ruff_selects(check, code));
    let held = |hit: &Hit| {
        findings.iter().any(|f| f.path == hit.path && f.line == hit.line && f.col == hit.col && f.what == hit.what)
    };
    silenced
        .iter()
        .filter(|(code, hit)| {
            ruff_selects(&rule.check, code)
                && !(project_rule && taos(code))
                && (only.is_empty() || only.iter().any(|entry| covers(entry, &hit.path)))
                && rule.applies(&hit.path)
                && !held(hit)
        })
        .map(|(code, hit)| SilencedHit {
            rule: rule.id.clone(),
            code: code.clone(),
            path: hit.path.clone(),
            project_side: merge.settings_win == SettingsWin::Project || project_rule,
        })
        .collect()
}
