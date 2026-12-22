// codechi:test rit
//! Unit test for engine_keep.rs: each per-file engine's predicate, and each layers engine's manifest predicate, judges
//! a path of its own type and one of another; every other engine has none.

use crate::engine_keep::engine_keep;
use rules::Engine;
use std::path::Path;

#[test]
fn engine_keep_cases() {
    let rows: [(Engine, &str, Option<bool>); 38] = [
        (Engine::ClangTidy, "src/a.cpp", Some(true)),
        (Engine::ClangTidy, "src/a.h", Some(false)),
        (Engine::Pmd, "src/A.java", Some(true)),
        (Engine::Pmd, "src/A.kt", Some(false)),
        (Engine::Mypy, "pkg/a.pyi", Some(true)),
        (Engine::Mypy, "pkg/a.rs", Some(false)),
        (Engine::Detekt, "src/A.kts", Some(true)),
        (Engine::Detekt, "src/A.java", Some(false)),
        (Engine::Dart, "lib/a.dart", Some(true)),
        (Engine::Dart, "lib/a.DART", Some(false)),
        (Engine::Phpstan, "src/a.php", Some(true)),
        (Engine::Phpstan, "src/a.phtml", Some(false)),
        (Engine::Actionlint, ".github/workflows/ci.yml", Some(true)),
        (Engine::Actionlint, "ci.yml", Some(false)),
        (Engine::Sqlfluff, "db/q.sql.j2", Some(true)),
        (Engine::Sqlfluff, "db/q.txt", Some(false)),
        (Engine::Hadolint, "api/web.Dockerfile", Some(true)),
        (Engine::Hadolint, "Dockerfile.dev", Some(false)),
        (Engine::Yamllint, ".yamllint", Some(true)),
        (Engine::Yamllint, "a.json", Some(false)),
        (Engine::Vale, "docs/a.rst", Some(true)),
        (Engine::Vale, "docs/a.json", Some(false)),
        (Engine::Stylelint, "web/a.CSS", Some(true)),
        (Engine::Stylelint, "web/a.scss", Some(false)),
        (Engine::Markdownlint, "README.markdown", Some(true)),
        (Engine::Markdownlint, "README.txt", Some(false)),
        (Engine::CargoMetadata, "crates/a/Cargo.toml", Some(true)),
        (Engine::CargoMetadata, "Cargo.lock", Some(false)),
        (Engine::SwiftPackage, "pkg/Package.swift", Some(true)),
        (Engine::SwiftPackage, "Package.resolved", Some(false)),
        (Engine::Clippy, "src/lib.rs", None),
        (Engine::Ruff, "a.py", None),
        (Engine::Pylint, "a.py", None),
        (Engine::Vulture, "a.py", None),
        (Engine::ShellCheck, "a.sh", None),
        (Engine::SwiftLint, "a.swift", None),
        (Engine::Eslint, "a.js", None),
        (Engine::CargoAudit, "Cargo.lock", None),
    ];
    for (engine, path, expected) in rows {
        assert_eq!(engine_keep(engine).map(|keep| keep(Path::new(path))), expected, "{engine:?} {path}");
    }
}
