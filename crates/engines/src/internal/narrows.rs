use crate::entry::Narrow;
use crate::entry_of::entry_of;
use crate::gitleaks::settings_held;
use crate::runs_apart::runs_apart;
use crate::types::Stop;
use ports::Files;
use rules::{Engine, RelPath, Rule};
use std::path::Path;

pub(crate) fn narrows(rule: &Rule, folder: Result<&Path, &Stop>, given: &[RelPath], files: &dyn Files) -> bool {
    let count_mode = rule.engine == Engine::AstGrep && rule.params.contains_key("count");
    let own_settings =
        rule.engine == Engine::Gitleaks && folder.is_ok_and(|folder| settings_held(folder, given, files));
    entry_of(rule.engine).narrow != Narrow::Cannot && !runs_apart(rule) && !count_mode && !own_settings
}
