//! `check_ruff_params`: a ruff rule's `params.ignore` and `params.per_file_ignores`.

use super::problem_at::problem_at;
use crate::{Engine, Problem};
use toml::Spanned;
use toml::de::{DeTable, DeValue};

const IGNORE_FIX: &str = "Write `params.ignore` as a list of selectors, e.g. `ignore = [\"E501\"]`.";
const PER_FILE_FIX: &str = "Write `params.per_file_ignores` as a table of glob to selectors, e.g. \
                            `per_file_ignores = { \"tests/**\" = [\"S101\"] }`.";
const DASH_FIX: &str = "A selector or glob is never an engine option: remove the leading '-'.";

/// When `engine` is ruff and the raw `[[rule]]` or `[[override]]` `table` has a `params` table: `params.ignore` must
/// be a list of strings, and `params.per_file_ignores` a table of glob to list of strings, each a Problem at the value
/// or item that is not. A selector, or a glob, that starts with '-' is a Problem too: ruff would take it as an
/// option. The globs are not compiled: ruff reads them. Any other engine, and a `params` that is not a table, are
/// left alone (the type checks report the latter).
pub(crate) fn check_ruff_params(text: &str, table: &DeTable, engine: Option<Engine>, out: &mut Vec<Problem>) {
    if engine != Some(Engine::Ruff) {
        return;
    }
    let Some(params) = table.get("params").and_then(|v| v.get_ref().as_table()) else {
        return;
    };
    if let Some(ignore) = params.get("ignore") {
        check_selectors(text, "params.ignore", ignore, IGNORE_FIX, out);
    }
    let Some(per_file) = params.get("per_file_ignores") else {
        return;
    };
    let Some(globs) = per_file.get_ref().as_table() else {
        let what = format!(
            "`params.per_file_ignores` must be a table of glob to list of strings, not {}",
            per_file.get_ref().type_str()
        );
        out.push(problem_at(text, per_file.span().start, what, PER_FILE_FIX));
        return;
    };
    for (glob, selectors) in globs {
        let glob_name = glob.get_ref().as_ref();
        if glob_name.starts_with('-') {
            let what = format!("params.per_file_ignores \"{glob_name}\" begins with '-'");
            out.push(problem_at(text, glob.span().start, what, DASH_FIX));
        }
        let label = format!("params.per_file_ignores.\"{glob_name}\"");
        check_selectors(text, &label, selectors, PER_FILE_FIX, out);
    }
}

/// A Problem when `value`, written at `label`, is not a list, at each item that is not a string (both with `fix`),
/// and at each string item that starts with '-'.
fn check_selectors(text: &str, label: &str, value: &Spanned<DeValue>, fix: &str, out: &mut Vec<Problem>) {
    let Some(items) = value.get_ref().as_array() else {
        let what = format!("`{label}` must be a list of strings, not {}", value.get_ref().type_str());
        out.push(problem_at(text, value.span().start, what, fix));
        return;
    };
    for (i, item) in items.iter().enumerate() {
        let at = item.span().start;
        match item.get_ref().as_str() {
            None => {
                let ty = item.get_ref().type_str();
                out.push(problem_at(text, at, format!("`{label}` must be a list of strings; item {} is {ty}", i + 1), fix));
            }
            Some(s) if s.starts_with('-') => {
                out.push(problem_at(text, at, format!("{label} \"{s}\" begins with '-'"), DASH_FIX));
            }
            Some(_) => {}
        }
    }
}
