//! Every installed engine reports a tested version, and every entry lists well-formed tested lines.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use engines::{availability_in, entry_of, Availability};
use rules::Engine;

const ENGINES: [Engine; 30] = [
    Engine::Clippy,
    Engine::SwiftLint,
    Engine::Ruff,
    Engine::AstGrep,
    Engine::Tessera,
    Engine::ShellCheck,
    Engine::Git,
    Engine::Pylint,
    Engine::ClangTidy,
    Engine::GolangciLint,
    Engine::Gitleaks,
    Engine::CargoAudit,
    Engine::Vulture,
    Engine::Periphery,
    Engine::Rubocop,
    Engine::Pmd,
    Engine::Mypy,
    Engine::Detekt,
    Engine::Eslint,
    Engine::Dart,
    Engine::Phpstan,
    Engine::Actionlint,
    Engine::Sqlfluff,
    Engine::Hadolint,
    Engine::Yamllint,
    Engine::Vale,
    Engine::Stylelint,
    Engine::Markdownlint,
    Engine::CargoMetadata,
    Engine::SwiftPackage,
];

struct TempFolder(PathBuf);

impl TempFolder {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "cctao-tested-versions-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn installed_engines_have_tested_versions_or_are_absent() {
    let folder = TempFolder::new();
    let folder_path = folder.0.canonicalize().unwrap();
    let mut failures = Vec::new();
    for engine in ENGINES {
        let entry = entry_of(engine);
        match availability_in(engine, &folder_path) {
            Availability::NotAvailable { why } if engine == Engine::Tessera => {
                if entry.never != Some(why.as_str()) || !entry.lines.is_empty() {
                    failures.push(format!("{}: {why} (lines: {:?})", entry.name, entry.lines));
                }
            }
            Availability::Available if engine != Engine::Tessera => {}
            Availability::NotAvailable { why }
                if why.ends_with(" not found on PATH")
                    && !why.contains("was tested with")
                    && !why.starts_with("cannot read") => {}
            result => failures.push(format!("{}: {result:?}", entry.name)),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn tested_lines_have_the_required_parts() {
    let mut failures = Vec::new();
    for engine in ENGINES {
        let entry = entry_of(engine);
        if engine == Engine::Tessera {
            if !entry.lines.is_empty() {
                failures.push(format!("{}: {:?}", entry.name, entry.lines));
            }
            continue;
        }
        if entry.lines.is_empty() {
            failures.push(format!("{}: no tested lines", entry.name));
        }
        for line in entry.lines {
            let parts: Vec<_> = line.split('.').collect();
            let count = if engine == Engine::Clippy { 3 } else { 2 };
            if parts.len() != count || parts.iter().any(|part| part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit())) {
                failures.push(format!("{}: {line}", entry.name));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
