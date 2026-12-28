use crate::in_scope::in_scope;
use crate::Skipped;
use ports::WorkTreeState;
use rules::{RelPath, Rule};
use std::path::Path;

const LEFT_OUT: &str = "git marks it skip-worktree; no engine was given it";
const MISSING: &str = "tracked but not in the working tree; no engine was given it";

pub(crate) fn absent_skipped(
    rule: &Rule,
    absent: &[(RelPath, WorkTreeState)],
    only: &[RelPath],
    keep: &dyn Fn(&Path) -> bool,
) -> Vec<Skipped> {
    if only.is_empty() {
        return Vec::new();
    }
    absent.iter().filter_map(|(path, state)| {
        let why = match state {
            WorkTreeState::CheckedOut => return None,
            WorkTreeState::LeftOut => LEFT_OUT,
            WorkTreeState::Missing => MISSING,
        };
        (in_scope(rule, path, only) && keep(Path::new(path.as_str()))).then(|| Skipped {
            rule: rule.id.clone(), engine: rule.engine, path: path.clone(), why: why.into(),
        })
    }).collect()
}
