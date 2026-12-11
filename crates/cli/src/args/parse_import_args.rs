//! `parse_import_args`: the arguments after `cctao import`.

use std::path::PathBuf;

use super::flag_value::flag_value;
use super::{ImportArgs, ImportMode, UsageError};

/// The engine `cctao import` takes, named in the fix of an error about it.
const ENGINE_FIX: &str = "Run cctao import ruff.";
/// The fix of an error about what follows `cctao import ruff`.
const FLAGS_FIX: &str = "Run cctao help to see the flags of cctao import ruff.";

/// `ruff` first, then `--rules <path>`, `--dry-run` and `--restore`, in any order. No engine, or one other than
/// `ruff`, is a usage error naming ruff; `--dry-run` with `--restore`, any other flag and a positional argument are
/// usage errors. A flag given twice keeps its last value here: `parse_args` reports the repeat.
pub(super) fn parse_import_args(args: &[String]) -> Result<ImportArgs, UsageError> {
    let Some((engine, flags)) = args.split_first() else {
        return Err(error("cctao import needs the engine to import from".to_string(), ENGINE_FIX));
    };
    if engine != "ruff" {
        return Err(error(format!("unknown engine to import '{engine}'"), ENGINE_FIX));
    }
    let mut parsed = ImportArgs { rules: None, mode: ImportMode::Import };
    let (mut dry_run, mut restore) = (false, false);
    let mut rest = flags.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--rules" => parsed.rules = Some(PathBuf::from(flag_value("--rules", "<path>", &mut rest)?)),
            "--dry-run" => dry_run = true,
            "--restore" => restore = true,
            flag if flag.starts_with('-') => {
                return Err(error(format!("unknown flag '{flag}' for cctao import ruff"), FLAGS_FIX))
            }
            other => return Err(error(format!("unexpected argument '{other}' for cctao import ruff"), FLAGS_FIX)),
        }
    }
    parsed.mode = match (dry_run, restore) {
        (true, true) => {
            return Err(error(
                "--dry-run and --restore cannot be given together".to_string(),
                "Give --dry-run or --restore, not both.",
            ))
        }
        (true, false) => ImportMode::DryRun,
        (false, true) => ImportMode::Restore,
        (false, false) => ImportMode::Import,
    };
    Ok(parsed)
}

fn error(what: String, fix: &str) -> UsageError {
    UsageError { what, fix: fix.to_string() }
}
