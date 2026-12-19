use crate::actionlint::is_workflow;
use crate::cargo_metadata::is_cargo_manifest;
use crate::clang_tidy::is_c_source;
use crate::dart::is_dart_source;
use crate::detekt::is_kotlin_source;
use crate::hadolint::is_dockerfile;
use crate::markdownlint_cli2::is_markdown_source;
use crate::mypy::is_python_source;
use crate::phpstan::is_php_source;
use crate::pmd::is_java_source;
use crate::sqlfluff::is_sql_source;
use crate::stylelint::is_css_source;
use crate::swift_package::is_swift_manifest;
use crate::vale::is_vale_source;
use crate::yamllint::is_yaml_source;
use rules::Engine;
use std::path::Path;

pub(crate) fn engine_keep(engine: Engine) -> Option<fn(&Path) -> bool> {
    let keep: fn(&Path) -> bool = match engine {
        Engine::ClangTidy => is_c_source,
        Engine::Pmd => is_java_source,
        Engine::Mypy => is_python_source,
        Engine::Detekt => is_kotlin_source,
        Engine::Dart => is_dart_source,
        Engine::Phpstan => is_php_source,
        Engine::Actionlint => is_workflow,
        Engine::Sqlfluff => is_sql_source,
        Engine::Hadolint => is_dockerfile,
        Engine::Yamllint => is_yaml_source,
        Engine::Vale => is_vale_source,
        Engine::Stylelint => is_css_source,
        Engine::Markdownlint => is_markdown_source,
        Engine::CargoMetadata => is_cargo_manifest,
        Engine::SwiftPackage => is_swift_manifest,
        Engine::Ripgrep => |_| true,
        _ => return None,
    };
    Some(keep)
}
