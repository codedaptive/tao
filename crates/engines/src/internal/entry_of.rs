//! `entry_of`: the registry of engines, each engine's entry.

use crate::actionlint::ACTIONLINT;
use crate::ast_grep::AST_GREP;
use crate::cargo_audit::CARGO_AUDIT;
use crate::cargo_metadata::CARGO_METADATA;
use crate::clang_tidy::CLANG_TIDY;
use crate::clippy::CLIPPY;
use crate::dart::DART;
use crate::detekt::DETEKT;
use crate::entry::{Entry, Narrow, Params, Pick};
use crate::eslint::ESLINT;
use crate::git::GIT;
use crate::gitleaks::GITLEAKS;
use crate::golangci_lint::GOLANGCI_LINT;
use crate::hadolint::HADOLINT;
use crate::markdownlint_cli2::MARKDOWNLINT;
use crate::mypy::MYPY;
use crate::periphery::PERIPHERY;
use crate::phpstan::PHPSTAN;
use crate::pmd::PMD;
use crate::pylint::PYLINT;
use crate::rubocop::RUBOCOP;
use crate::ruff::RUFF;
use crate::shellcheck::SHELLCHECK;
use crate::sqlfluff::SQLFLUFF;
use crate::stylelint::STYLELINT;
use crate::swift_package::SWIFT_PACKAGE;
use crate::swiftlint::SWIFTLINT;
use crate::tessera::TESSERA;
use crate::types::Stop;
use crate::vale::VALE;
use crate::vulture::VULTURE;
use crate::yamllint::YAMLLINT;
use crate::ParseError;
use rules::Engine;

const NO_ADAPTER: &str = "no adapter for this engine in this build";

static PLACEHOLDER: Entry = Entry {
    name: Engine::Tessera.name(),
    engine: Engine::Tessera,
    program: "",
    needs: &[],
    never: Some(NO_ADAPTER),
    args: &[],
    pick: Pick::None,
    params: Params::Args(&[]),
    config: None,
    after: &[],
    narrow: Narrow::Cannot,
    version: None,
    lines: &[],
    since: &[],
    refuse: |_| None,
    unknown: |_, _| None,
    read: |_, _, _, _| Err(ParseError { why: NO_ADAPTER.to_string() }),
    run: |_, _, _, _| Err(Stop::NotAvailable { why: NO_ADAPTER.to_string() }),
};

pub fn entry_of(engine: Engine) -> &'static Entry {
    match engine {
        Engine::Clippy => &CLIPPY,
        Engine::SwiftLint => &SWIFTLINT,
        Engine::Ruff => &RUFF,
        Engine::AstGrep => &AST_GREP,
        Engine::Tessera => &TESSERA,
        Engine::ShellCheck => &SHELLCHECK,
        Engine::Git => &GIT,
        Engine::Pylint => &PYLINT,
        Engine::ClangTidy => &CLANG_TIDY,
        Engine::GolangciLint => &GOLANGCI_LINT,
        Engine::Gitleaks => &GITLEAKS,
        Engine::CargoAudit => &CARGO_AUDIT,
        Engine::Vulture => &VULTURE,
        Engine::Periphery => &PERIPHERY,
        Engine::Rubocop => &RUBOCOP,
        Engine::Pmd => &PMD,
        Engine::Mypy => &MYPY,
        Engine::Detekt => &DETEKT,
        Engine::Eslint => &ESLINT,
        Engine::Dart => &DART,
        Engine::Phpstan => &PHPSTAN,
        Engine::Actionlint => &ACTIONLINT,
        Engine::Sqlfluff => &SQLFLUFF,
        Engine::Hadolint => &HADOLINT,
        Engine::Yamllint => &YAMLLINT,
        Engine::Vale => &VALE,
        Engine::Stylelint => &STYLELINT,
        Engine::Markdownlint => &MARKDOWNLINT,
        Engine::CargoMetadata => &CARGO_METADATA,
        Engine::SwiftPackage => &SWIFT_PACKAGE,
        #[allow(unreachable_patterns)]
        _ => &PLACEHOLDER,
    }
}
