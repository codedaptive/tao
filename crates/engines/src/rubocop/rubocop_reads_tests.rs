// codechi:test zut
use super::rubocop_reads;
use crate::reads_at::ReadsAt;
use rules::{Engine, RelPath, Rule};
use std::path::{Path, PathBuf};

#[test]
fn rubocop_reads_lists_applicable_configs() {
    let rows: &[(Option<&str>, &[&str], &[&str])] = &[
        (None, &[], &[]),
        (None, &["/h/r/app/sub/.rubocop.yml", "/h/r/.rubocop.yml", "/h/.rubocop.yml"],
            &["/h/r/.rubocop.yml", "/h/r/app/sub/.rubocop.yml"]),
        (None, &["/h/r/Gemfile", "/h/r/.config/.rubocop.yml", "/h/.rubocop.yml"], &["/h/r/.config/.rubocop.yml"]),
        (None, &["/h/r/gems.rb", "/h/r/.config/rubocop/config.yml"], &["/h/r/.config/rubocop/config.yml"]),
        (None, &["/h/r/Gemfile", "/h/.rubocop.yml", "/x/rubocop/config.yml"], &["/h/.rubocop.yml"]),
        (None, &["/h/r/app/Gemfile", "/h/r/.rubocop.yml", "/x/rubocop/config.yml"], &["/x/rubocop/config.yml"]),
        (Some("own.yml"), &["/h/r/app/own.yml", "/h/r/app/sub/.rubocop.yml"], &["/h/r/app/own.yml"]),
    ];
    for &(config, present, expected) in rows {
        let mut rule = Rule::new("r", Engine::Rubocop, "Lint/UselessAssignment");
        rule.config = config.map(String::from);
        let at = ReadsAt {
            folder: Path::new("/h/r/app"), top: Path::new("/h/r"),
            files: &[RelPath::new("a.rb"), RelPath::new("sub/b.rb")],
            read: &|path| present.iter().any(|file| Path::new(file) == path).then(String::new),
            fs: &ports_fakes::FakeFiles::new(),
            env: &|key| match key {
                "HOME" => Some("/h".into()),
                "XDG_CONFIG_HOME" => Some("/x".into()),
                _ => None,
            },
        };
        assert_eq!(rubocop_reads(&rule, &at), expected.iter().map(PathBuf::from).collect::<Vec<_>>(), "{present:?}");
    }
}
