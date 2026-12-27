use std::path::Path;

use super::fixture_rules::fixture_rules;
use super::generated_files::generated_files;
use super::perf_fixture::PerfFixture;
use crate::repo::Repo;

pub fn generated_fixture(parent: &Path) -> (Repo, PerfFixture) {
    let repo = Repo::new_in(parent);
    repo.write("tao.toml", &fixture_rules());
    repo.write("rules/no-unwrap.yml", NO_UNWRAP);
    for (path, text) in generated_files(false) {
        repo.write(&path, &text);
    }
    let base = repo.commit("base: 1,000 files");
    for (path, text) in generated_files(true) {
        repo.write(&path, &text);
    }
    repo.commit("a change touching 100 files");
    let fixture = PerfFixture {
        name: "generated-1000",
        top: repo.path().to_path_buf(),
        args: vec!["check".into(), "--base".into(), base],
        engines: vec!["ast-grep".into(), "ruff".into(), "swiftlint".into()],
    };
    (repo, fixture)
}

const NO_UNWRAP: &str = r#"id: no-unwrap
language: rust
message: unwrap can panic
severity: error
rule:
  pattern: $X.unwrap()
"#;
