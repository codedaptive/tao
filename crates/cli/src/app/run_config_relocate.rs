use super::absolute_home::absolute_home;
use super::report_to::report_to;
use super::write_usage_error::write_usage_error;
use crate::home_files::relocate_config;
use crate::{Home, UsageError};
use engines::HOME_VAR;
use std::io::Write;

pub(super) fn run_config_relocate(home: Home, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let result = absolute_home(home).and_then(|home| match home {
        Some(path) if path.is_absolute() => relocate_config(&path),
        _ => Err(UsageError {
            what: format!("{HOME_VAR} is not set to an absolute folder"),
            fix: format!("Set {HOME_VAR} to your absolute home folder, then run cctao config relocate."),
        }),
    });
    report_to(out, err, |out, err| match result {
        Ok((source, target)) => {
            let _ = writeln!(out, "relocated {} to {}", source.display(), target.display());
            0
        }
        Err(error) => {
            write_usage_error(err, &error);
            2
        }
    })
}
