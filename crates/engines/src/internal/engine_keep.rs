//! `engine_keep`: the file-type predicate of each engine whose no-file step lists its files through `source_files`;
//! `checked_files` adds the predicates of the other engines whose checked files it picks by type.

use crate::actionlint::is_workflow;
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
use crate::vale::is_vale_source;
use crate::yamllint::is_yaml_source;
use rules::Engine;
use std::path::Path;

/// The predicate that picks, from its folder's files, the files `engine` is given one by one: clang-tidy
/// `is_c_source`, PMD `is_java_source`, mypy `is_python_source`, detekt `is_kotlin_source`, dart `is_dart_source`,
/// phpstan `is_php_source`, actionlint `is_workflow`, sqlfluff `is_sql_source`, hadolint `is_dockerfile`, yamllint
/// `is_yaml_source`, vale `is_vale_source`, stylelint `is_css_source`, markdownlint `is_markdown_source`. `None` for
/// every other engine: it walks its folder itself, checks a whole crate or one lock file, or (ShellCheck) has its scripts chosen by
/// their shebang, which a path alone cannot tell.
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
        _ => return None,
    };
    Some(keep)
}
