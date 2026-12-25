use super::{
    allow_names_check, cargo_root, clippy_records, known_lint, lint_group, lint_groups_cmd, locate_workspace_cmd,
    package_cmd, parse_lint_groups, parse_lints, parse_locate_workspace, Rejection,
};
use crate::check_run::check_run;
use crate::entry::{entry_cmd, param_args, param_why, threshold_run, Entry};
use crate::host::Host;
use crate::parse_failed::parse_failed;
use crate::ran::ran;
use crate::types::{Hit, Stop};
use rules::Rule;
use std::ffi::OsStr;
use std::path::Path;

pub(crate) fn hits_clippy(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let mut args = param_args(entry, &rule.params)
        .map_err(|err| Stop::Failed { code: None, stderr: param_why(entry.name, err) })?;
    if let Some(stderr) = allow_names_check(&rule.check, &rule.params) {
        return Err(Stop::Failed { code: None, stderr });
    }
    let threshold = threshold_run(entry, rule, folder, host.ports.files)
        .map_err(|stderr| Stop::Failed { code: None, stderr })?;
    let root = cargo_root(folder, host.ports.files)?
        .ok_or_else(|| Stop::NoCargoProject { why: "no Cargo.toml at or above the rule file's folder".to_string() })?;
    let help = ran(&lint_groups_cmd(&root), host)?;
    let groups = parse_lint_groups(&help).map_err(|err| parse_failed(&help, err))?;
    if lint_group(&rule.check, &groups) {
        let stderr = format!(
            "clippy check `{}` is a lint group: cctao cannot tell its lints from other warnings, so it cannot report it; name each lint, or use `warnings`",
            rule.check
        );
        return Err(Stop::Failed { code: None, stderr });
    }
    let lints = parse_lints(&help).map_err(|err| parse_failed(&help, err))?;
    if !known_lint(&rule.check, &lints) {
        return Err(Stop::UnknownCheck {
            said: "it is not a lint this toolchain lists (clippy-driver -W help)".to_string(),
        });
    }
    let located = ran(&locate_workspace_cmd(&root), host)?;
    let named = parse_locate_workspace(&located).map_err(|err| parse_failed(&located, err))?;
    let workspace = host.ports.files.resolve_dir(&named).map_err(|err| Stop::Failed {
        code: None,
        stderr: format!("cannot resolve the workspace root {}: {err}", named.display()),
    })?;
    args.extend(threshold.iter().flat_map(|threshold| threshold.args.iter().cloned()));
    let mut cmd = package_cmd(entry_cmd(entry, OsStr::new(&rule.check), &args, None, &root, host.ports), &root, folder, host)?;
    cmd.env.extend(threshold.iter().flat_map(|threshold| threshold.env.iter().cloned()));
    let linted = check_run(&cmd, host, rule);
    drop(threshold);
    let out = linted?;
    (entry.read)(&out, &rule.check, &workspace, folder).map_err(|err| {
        match clippy_records(&String::from_utf8_lossy(&out.stdout), &[rule.check.as_str()]) {
            Err(Rejection::FailedBuild(errors)) => Stop::FailedBuild {
                code: out.code,
                stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
                errors,
            },
            _ => parse_failed(&out, err),
        }
    })
}
