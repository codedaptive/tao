// codechi:test zut
use crate::engine_reads::engine_reads;
use crate::reads_at::ReadsAt;
use rules::{Engine, RelPath, Rule};
use std::path::Path;

#[test]
fn each_reader_returns_its_own_inputs() {
    let root = Path::new(if cfg!(windows) { r"C:\" } else { "/" });
    let folder = Path::new("/repo");
    for (engine, input, config) in [
        (Engine::Actionlint, "ci.yml", ".github/actionlint.yaml"),
        (Engine::AstGrep, "a.rs", "sgconfig.yml"),
        (Engine::CargoAudit, "Cargo.lock", ".cargo/audit.toml"),
        (Engine::CargoMetadata, "Cargo.toml", ".cargo/config.toml"),
        (Engine::Clippy, "src/lib.rs", "Cargo.toml"),
        (Engine::Dart, "main.dart", "pubspec.yaml"),
        (Engine::Eslint, "a.js", "eslint.config.js"),
        (Engine::Git, "a.py", ".git/config"),
        (Engine::Gitleaks, "a.py", ".gitleaksignore"),
        (Engine::GolangciLint, "a.go", ".golangci.yml"),
        (Engine::Hadolint, "Dockerfile", ".hadolint.yaml"),
        (Engine::Markdownlint, "a.md", ".markdownlint.json"),
        (Engine::Mypy, "a.py", "mypy.ini"),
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
            fs: &ports_fakes::FakeFiles::new().with_file(folder.join(config), "[settings]"), env: &|_| None,
        };
        let expected = match engine {
            Engine::AstGrep => root.join(folder).join(config),
            _ => folder.join(config),
        };
        assert_eq!(engine_reads(&Rule::new("r", engine, "check"), &at), Ok(vec![expected]), "{engine:?}");
    }
}
