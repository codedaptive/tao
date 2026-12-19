use super::discover_rule_file::discover_rule_file;
use super::import_ruff::import_ruff;
use super::import_world::ImportWorld;
use super::imports_path::imports_path;
use super::read_imports::read_imports;
use super::restore_import::restore_import;
use super::restore_refusal::RestoreRefusal;
use super::write_usage_error::write_usage_error;
use crate::{ImportArgs, ImportMode, UsageError};
use engines::HOME_VAR;
use std::io::Write;
use std::path::{Path, PathBuf};

pub(crate) fn run_import(
    args: &ImportArgs,
    cwd: &Path,
    world: &ImportWorld,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let (folder, rules) = match args.mode {
        ImportMode::Restore => {
            (args.rules.as_ref().map_or(cwd.to_path_buf(), |flag| folder_of(&cwd.join(flag))), None)
        }
        _ => match discover_rule_file(args.rules.as_deref(), cwd, &|| (world.toplevel)(cwd), &Path::is_file) {
            Ok(rules) => (folder_of(&rules), Some(rules)),
            Err(e) => return usage(err, &e),
        },
    };
    let top = match (world.toplevel)(&folder) {
        Ok(top) => top,
        Err(e) => {
            let what = format!("git could not find the repository top of {}: {e}", folder.display());
            let fix = "Run the command inside a git repository, or give --rules a path inside one.".to_string();
            return usage(err, &UsageError { what, fix });
        }
    };
    let now = (world.now)();
    match (rules, world.home.as_deref()) {
        (Some(rules), _) if args.mode == ImportMode::DryRun => {
            import_ruff(world.files, &rules, &top, None, world.settings_verdict, out, err)
        }
        (_, None) => {
            let what = format!("{HOME_VAR} is not set: the import record cannot be written");
            let fix = format!("Set {HOME_VAR} to your home folder, then run the command again.");
            usage(err, &UsageError { what, fix })
        }
        (Some(rules), Some(home)) => {
            import_ruff(world.files, &rules, &top, Some((home, now)), world.settings_verdict, out, err)
        }
        (None, Some(home)) => match restore_newest(&top, home, now, out) {
            Ok(()) => 0,
            Err(refusal) => {
                let _ = writeln!(err, "cctao: cannot restore: {}\nnext: {}", refusal.what, refusal.fix);
                1
            }
        },
    }
}

/// The folder holding `file`.
fn folder_of(file: &Path) -> PathBuf {
    file.parent().unwrap_or(Path::new(".")).to_path_buf()
}

/// `write_usage_error` on `err`; returns 2.
fn usage(err: &mut dyn Write, e: &UsageError) -> u8 {
    write_usage_error(err, e);
    2
}

/// The newest open import of `top` (`read_imports` gives them newest first) put back with `restore_import`; none is
/// said on `out` and is Ok.
fn restore_newest(top: &Path, home: &Path, now: u64, out: &mut dyn Write) -> Result<(), RestoreRefusal> {
    let folder = top.display().to_string();
    let open = read_imports(home).map_err(|what| RestoreRefusal {
        what,
        fix: "Fix the cause above, then run the command again.".to_string(),
    })?;
    let Some(record) = open.iter().find(|record| record.folder == folder) else {
        let _ = writeln!(out, "nothing to restore: no open import of {folder} in {}", imports_path(home).display());
        return Ok(());
    };
    restore_import(record, home, now, out)
}
