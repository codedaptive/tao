// codechi:test zut
use super::silenced_by_settings_with;
use crate::fake_top::FAKE_TOP;
use crate::host::Host;
use crate::types::{CheckedRules, RuleRun};
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use rules::{Engine, RuleFile, RuleOutcome};
use std::path::Path;

#[test]
fn unresolved_repo_limits_settings_search_to_the_supplied_path() {
    let parent = Path::new(FAKE_TOP);
    let repo = parent.components().collect::<std::path::PathBuf>().join("repo");
    let mut file = RuleFile::parse("version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E7'\nfix = 'f'\n", Path::new(".")).unwrap();
    file.folder = "sub".into();
    let checked = CheckedRules { runs: vec![RuleRun::new("r".into(), Engine::Ruff, RuleOutcome::Findings(vec![]), Some(0))], engines: vec![] };
    let path = repo.join("ruff.toml");
    for (name, settings, expected) in [
        ("at repo", path.clone(), Err(format!("the ruff settings {} have an extend that is not a path", path.display()))),
        ("above repo", parent.join("ruff.toml"), Ok(vec![])),
    ] {
        let files = FakeFiles::new().with_folder(repo.join("sub")).with_file(settings, "extend = 42")
            .with_failing_call(FilesOp::ResolveDir, 2, FileError::NotFound);
        let host = Host {
            ports: crate::EnginePorts { files: &files, ..crate::fake_ports::fake_ports() },
            run: &|_| panic!("{name}: unexpected run"), on_path: &|_| true,
            raw_chars: &Default::default(), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
        };
        assert_eq!(silenced_by_settings_with(&file, Path::new("tao.toml"), &repo, &[], &checked, &host), expected, "{name}");
    }
}
