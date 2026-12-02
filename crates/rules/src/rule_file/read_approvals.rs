//! `read_approvals`: the rule file's top-level `[approvals]` table.

use super::check_keys::check_keys;
use super::problem_at::problem_at;
use super::required_string::required_string;
use super::wrong_type::wrong_type;
use crate::{Approvals, ApprovalsBy, Problem};
use toml::de::DeTable;

const PLACE: &str = "[approvals]";

/// The `[approvals]` table of `root`; None without one, or when it has any Problem. Its only key is `by`, "author" or
/// "signature" (SPEC-rules WO-rules-10, the switch); another word, another key, a missing `by` or an `approvals` that
/// is not a table is a Problem.
pub(crate) fn read_approvals(text: &str, root: &DeTable, out: &mut Vec<Problem>) -> Option<Approvals> {
    let value = root.get("approvals")?;
    let Some(table) = value.get_ref().as_table() else {
        out.push(wrong_type(text, "approvals", value, "a table with `by`"));
        return None;
    };
    let before = out.len();
    check_keys(text, table, &["by"], PLACE, out);
    let (word, at) = required_string(text, table, "by", PLACE, value.span().start, out)?;
    let Some(by) = [ApprovalsBy::Author, ApprovalsBy::Signature].into_iter().find(|by| by.name() == word) else {
        out.push(problem_at(
            text,
            at,
            format!("{PLACE} by \"{word}\" is neither \"author\" nor \"signature\""),
            "Write by = \"author\" or by = \"signature\".",
        ));
        return None;
    };
    (out.len() == before).then_some(Approvals { by })
}
