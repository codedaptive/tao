use super::CheckWorld;
use crate::UsageError;
use ccvcslib::VcsError;
use report::Oid;
use std::path::{Path, PathBuf};

pub(crate) fn resolve_base(
    base: Option<&str>,
    rule_file: &Path,
    world: &CheckWorld,
) -> Result<Option<(PathBuf, Oid)>, UsageError> {
    let Some(rev) = base else {
        return Ok(None);
    };
    let folder = match rule_file.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    let top = (world.toplevel)(folder).map_err(|g| match g {
        VcsError::NotAWorkingCopy => UsageError {
            what: format!(
                "the rule file {} is not inside a git repository; --base compares commits of the repository \
                 the rule file is in",
                rule_file.display()
            ),
            fix: "Put the rule file inside the repository, or run without --base.".to_string(),
        },
        g => UsageError {
            what: format!("git could not find the repository top for --base: {g}"),
            fix: "Run cctao check inside a git repository to use --base, or leave --base out.".to_string(),
        },
    })?;
    match (world.rev_parse)(&top, rev) {
        Ok(Some(oid)) => Ok(Some((top, oid))),
        Ok(None) => Err(UsageError {
            what: format!("base '{rev}' does not name a commit"),
            fix: "Pass a commit, branch or tag that exists, e.g. --base main.".to_string(),
        }),
        Err(g) => Err(UsageError {
            what: format!("git could not resolve base '{rev}': {g}"),
            fix: format!("Check that git runs here and that {rev} exists."),
        }),
    }
}
