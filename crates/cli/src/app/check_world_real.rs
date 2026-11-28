//! `CheckWorld::real`: the world wired to the real git, disk, engines, report, HOME, clock and CODETEAM_SESSION.

use super::availability_at::availability_at;
use super::git_rev_parse::git_rev_parse;
use super::git_toplevel::git_toplevel;
use super::now_secs::now_secs;
use super::CheckWorld;
use rules::RuleFile;
use std::path::{Path, PathBuf};

impl CheckWorld<'static> {
    /// The real world: `git_toplevel`, `Path::is_file`, `RuleFile::read`, `git_rev_parse` (git through ccvcslib),
    /// `engines::run_rules_versioned_at`, `availability_at`, `report::build_report_with_no_files`, HOME (`home`),
    /// the clock (`now_secs`) and CODETEAM_SESSION (`session`). Tests pass closures.
    pub fn real() -> CheckWorld<'static> {
        CheckWorld {
            toplevel: &git_toplevel,
            exists: &Path::is_file,
            read: &RuleFile::read,
            rev_parse: &git_rev_parse,
            run_rules: &engines::run_rules_versioned_at,
            availability: &availability_at,
            build_report: &report::build_report_with_no_files,
            home: &home,
            now: &now_secs,
            session: &session,
        }
    }
}

/// HOME from the environment; None when it is unset or empty.
fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").filter(|home| !home.is_empty()).map(PathBuf::from)
}

/// CODETEAM_SESSION from the environment (lossy UTF-8); None when it is unset.
fn session() -> Option<String> {
    std::env::var_os("CODETEAM_SESSION").map(|v| v.to_string_lossy().into_owned())
}
