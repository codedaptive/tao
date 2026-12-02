//! `co_change_hit`: a git `co_change` rule's finding, or none, from the files a change touches.

use super::CoChange;
use crate::types::Hit;
use rules::{RelPath, Rule};

/// The finding of `rule` asking `co` over `files` (the changed files, sorted by path, each with its first added line).
/// A is the files `co.changed` matches that `rule.applies` keeps; B is the files `co.with` matches, whatever the
/// rule's scope. Some only when A is non-empty and B empty: at A's first file and its line (no column), with the
/// text `<n> file(s) matching changed changed since the base (<first>[ and <n-1> more]), and no file matching with
/// did (<with globs, joined by ", ">)`.
pub(crate) fn co_change_hit(rule: &Rule, co: &CoChange, files: &[(RelPath, Option<u32>)]) -> Option<Hit> {
    if files.iter().any(|(path, _)| co.with.matches(path)) {
        return None;
    }
    let mut a = files.iter().filter(|(path, _)| co.changed.matches(path) && rule.applies(path));
    let (first, line) = a.next()?;
    let more = a.count();
    let first_text = match more {
        0 => first.as_str().to_string(),
        n => format!("{} and {n} more", first.as_str()),
    };
    Some(Hit {
        path: first.clone(),
        line: *line,
        col: None,
        what: format!(
            "{} file(s) matching changed changed since the base ({first_text}), and no file matching with did ({})",
            more + 1,
            co.with_globs.join(", ")
        ),
    })
}
