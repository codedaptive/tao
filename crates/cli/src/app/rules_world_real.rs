use super::availability_at::availability_at;
use super::git_blob_at::git_blob_at;
use super::git_commit_details::git_commit_details;
use super::git_commit_signature::git_commit_signature;
use super::git_commits_between::git_commits_between;
use super::git_rev_parse::git_rev_parse;
use super::git_toplevel::git_toplevel;
use super::real_ports::real_ports;
use super::rule_availability_at::rule_availability_at;
use super::rule_file_on_disk::rule_file_on_disk;
use super::version_at::version_at;
use super::RulesWorld;
use ports::Clock;
use report::Oid;
use std::path::Path;

impl RulesWorld<'static> {
    pub fn real() -> RulesWorld<'static> {
        let ports = real_ports();
        RulesWorld {
            toplevel: Box::leak(Box::new(move |dir: &Path| git_toplevel(ports.repo, dir))),
            exists: &Path::is_file,
            read: &rule_file_on_disk,
            availability: Box::leak(Box::new(move |rule: &rules::Rule, folder: &Path| {
                rule_availability_at(rule, folder, ports)
            })),
            installed: Box::leak(Box::new(move |engine, folder: &Path| {
                availability_at(engine, folder, ports)
            })),
            version: Box::leak(Box::new(move |engine, folder: &Path| {
                version_at(engine, folder, ports)
            })),
            now: &|| host::SystemClock::new().wall_secs(),
            rev_parse: Box::leak(Box::new(move |dir: &Path, name: &str| {
                git_rev_parse(ports.repo, dir, name)
            })),
            blob_at: Box::leak(Box::new(move |dir: &Path, oid: &Oid, path: &str| {
                git_blob_at(ports.repo, dir, oid, path)
            })),
            commits_between: Box::leak(Box::new(move |dir: &Path, base: &Oid, head: &Oid| {
                git_commits_between(ports.repo, dir, base, head)
            })),
            commit_details: Box::leak(Box::new(move |dir: &Path, oid: &Oid| {
                git_commit_details(ports.repo, dir, oid)
            })),
            commit_signature: Box::leak(Box::new(move |dir: &Path, oid: &Oid| {
                git_commit_signature(ports.repo, dir, oid)
            })),
            now_bytes: &now_bytes,
            no_file_rules: Box::leak(Box::new(move |file: &rules::RuleFile, repo: &Path| {
                engines::no_file_rules(file, repo, ports)
            })),
            ruff_project_rule: Box::leak(Box::new(move |file: &rules::RuleFile, repo: &Path| {
                engines::ruff::ruff_project_rule_read(file, repo, ports)
            })),
        }
    }
}

fn now_bytes(path: &Path) -> Option<Vec<u8>> {
    std::fs::read(path).ok()
}
