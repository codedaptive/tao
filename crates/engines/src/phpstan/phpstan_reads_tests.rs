// codechi:test zut
use super::phpstan_reads;
use crate::reads_at::ReadsAt;
use rules::{Engine, Rule};
use std::path::{Path, PathBuf};

#[test]
fn phpstan_reads_lists_applicable_configs() {
    let rows: &[(Option<&str>, &[&str], &[&str])] = &[
        (None, &["/r/phpstan.neon"], &[]),
        (None, &["/r/app/phpstan.dist.neon"], &["/r/app/phpstan.dist.neon"]),
        (None, &["/r/app/.phpstan.neon", "/r/app/phpstan.dist.neon"], &["/r/app/.phpstan.neon"]),
        (Some("own"), &["/r/app/.phpstan.neon", "/r/app/own"], &["/r/app/own"]),
        (Some("own"), &["/r/app/.phpstan.neon"], &[]),
    ];
    for &(config, present, expected) in rows {
        let mut rule = Rule::new("r", Engine::Phpstan, "5");
        rule.config = config.map(String::from);
        let at = ReadsAt {
            folder: Path::new("/r/app"), top: Path::new("/r"),
            files: &[],
            read: &|path| present.iter().any(|file| Path::new(file) == path).then(String::new),
            fs: &ports_fakes::FakeFiles::new(),
            env: &|_| None,
        };
        assert_eq!(phpstan_reads(&rule, &at), expected.iter().map(PathBuf::from).collect::<Vec<_>>(), "{present:?}");
    }
}
