use super::make_folder::make_folder;
use super::remove_case::remove_case;
use super::BaselineWorld;
use ccvcslib::{GitEnvPolicy, GitVcs, Vcs};
use std::fs;
use std::io;
use std::path::Path;
use std::sync::LazyLock;

/// Every set built into cctao with its ready mark, from `rules::baseline_sets`: read once, as `default_sets` borrows it
/// for the whole process.
static SETS: LazyLock<Vec<(String, bool)>> = LazyLock::new(rules::baseline_sets);

impl<'a> BaselineWorld<'a> {
    pub fn real(
        ports: engines::EnginePorts<'a>,
        report_ports: &'a report::ReportPorts<'a>,
    ) -> BaselineWorld<'a> {
        BaselineWorld {
            repo: ports.repo,
            files: ports.files,
            report_ports,
            default_sets: &SETS,
            rules_of: &rules::baseline_rules,
            make_folder: Box::leak(Box::new(move || make_folder(ports.files, ports.repo))),
            write_file: &write_file,
            commit_all: &commit_all,
            remove_folder: &remove_case,
            run_rules: Box::leak(Box::new(move |file: &rules::RuleFile, repo: &Path, only: &[rules::RelPath], base: Option<&str>| {
                let memo = engines::ProbeMemo::default();
                engines::run_rules_versioned_at(file, repo, only, base, engines::EnginePorts { memo: &memo, ..ports })
            })),
        }
    }
}

fn commit_all(folder: &Path) -> io::Result<String> {
    VCS.stage_all(folder).map_err(|e| io::Error::other(format!("git add: {e}")))?;
    VCS.commit_index(folder, "cctao", "cctao@localhost", "base")
        .map(|revision| revision.0)
        .map_err(|e| io::Error::other(format!("git commit: {e}")))
}

/// The git every case folder is made, staged and committed with, under the environment policy the rest of cctao
/// uses.
const VCS: GitVcs = GitVcs { policy: GitEnvPolicy::Lifecycle };

/// Writes `text` at `path`, making its parent folders first. The path comes from `case_path`, which keeps it inside
/// the case folder.
fn write_file(path: &Path, text: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, text)
}
