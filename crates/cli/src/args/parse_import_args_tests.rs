// codechi:test zit
//! Tests for parse_import_args.rs: the engine word, each flag, the modes, and the usage errors.

use std::path::PathBuf;

use super::parse_import_args::parse_import_args;
use super::{ImportArgs, ImportMode, UsageError};

fn parse(args: &[&str]) -> Result<ImportArgs, UsageError> {
    parse_import_args(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>())
}

fn ok(rules: Option<&str>, mode: ImportMode) -> Result<ImportArgs, UsageError> {
    Ok(ImportArgs { rules: rules.map(PathBuf::from), mode })
}

fn error(what: &str, fix: &str) -> Result<ImportArgs, UsageError> {
    Err(UsageError { what: what.to_string(), fix: fix.to_string() })
}

const FLAGS_FIX: &str = "Run cctao help to see the flags of cctao import ruff.";

#[test]
fn parse_import_args_rows() {
    let rows: [(&[&str], Result<ImportArgs, UsageError>); 10] = [
        (&["ruff"], ok(None, ImportMode::Import)),
        (&["ruff", "--dry-run"], ok(None, ImportMode::DryRun)),
        (&["ruff", "--restore", "--rules", "sub/tao.toml"], ok(Some("sub/tao.toml"), ImportMode::Restore)),
        (&["ruff", "--rules", "t.toml", "--dry-run"], ok(Some("t.toml"), ImportMode::DryRun)),
        (&[], error("cctao import needs the engine to import from", "Run cctao import ruff.")),
        (&["swiftlint"], error("unknown engine to import 'swiftlint'", "Run cctao import ruff.")),
        (
            &["ruff", "--dry-run", "--restore"],
            error("--dry-run and --restore cannot be given together", "Give --dry-run or --restore, not both."),
        ),
        (&["ruff", "--json"], error("unknown flag '--json' for cctao import ruff", FLAGS_FIX)),
        (&["ruff", "src"], error("unexpected argument 'src' for cctao import ruff", FLAGS_FIX)),
        (&["ruff", "--rules"], error("--rules needs a value", "Write --rules <path>.")),
    ];
    for (args, want) in rows {
        assert_eq!(parse(args), want, "{args:?}");
    }
}
