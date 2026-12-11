//! `glob_table_text`: globs to codes written as a TOML inline table.
//! Covered by import_rule_text_tests.rs (through import_rule_text).

use super::list_text::list_text;
use super::toml_string::toml_string;

/// `{ "tests/*" = ["S101"], "x.py" = ["E501"] }`: each glob as a quoted key, in the order given.
pub(super) fn glob_table_text<'a>(globs: impl IntoIterator<Item = (&'a String, &'a Vec<String>)>) -> String {
    let entries: Vec<String> =
        globs.into_iter().map(|(glob, codes)| format!("{} = {}", toml_string(glob), list_text(codes))).collect();
    format!("{{ {} }}", entries.join(", "))
}
