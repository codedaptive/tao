// codechi:test zut
use crate::engine_reads::engine_reads;
use crate::reads_at::ReadsAt;
use rules::{Engine, RelPath, Rule};
use std::path::Path;

#[test]
fn each_reader_returns_its_own_inputs() {
    let folder = Path::new("/repo");
    for (engine, input, config) in [
        (Engine::Actionlint, "ci.yml", ".github/actionlint.yaml"),
        (Engine::AstGrep, "a.rs", "sgconfig.yml"),
        (Engine::CargoAudit, "Cargo.lock", ".cargo/audit.toml"),
        (Engine::CargoMetadata, "Cargo.toml", ".cargo/config.toml"),
        (Engine::Clippy, "src/lib.rs", "Cargo.toml"),
        (Engine::Eslint, "a.js", "eslint.config.js"),
        (Engine::Git, "a.py", ".git/config"),
        (Engine::Gitleaks, "a.py", ".gitleaksignore"),
        (Engine::GolangciLint, "a.go", ".golangci.yml"),
        (Engine::Markdownlint, "a.md", ".markdownlint.json"),
        (Engine::Phpstan, "a.php", ".phpstan.neon"),
        (Engine::Pylint, "a.py", "pylintrc"),
        (Engine::Rubocop, "a.rb", ".rubocop.yml"),
        (Engine::Ruff, "a.py", "ruff.toml"),
        (Engine::Sqlfluff, "a.sql", ".sqlfluff"),
        (Engine::Stylelint, "a.css", ".stylelintrc"),
        (Engine::SwiftLint, "a.swift", ".swiftlint.yml"),
        (Engine::Vale, "a.md", ".vale.ini"),
        (Engine::Yamllint, "a.yml", ".yamllint"),
    ] {
        let at = ReadsAt {
            folder, top: folder, files: &[RelPath::new(input)],
            read: &|path| (path == folder.join(config)).then(|| "[settings]".into()),
            fs: &ports_fakes::FakeFiles::new(), env: &|_| None,
        };
        assert_eq!(engine_reads(&Rule::new("r", engine, "check"), &at), [folder.join(config)], "{engine:?}");
    }
}
