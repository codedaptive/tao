//! `cut_pyproject_facts`: pyproject.toml's refusal and text for a cut's restore facts.
//! cut_pyproject_facts_tests.rs covers it.

/// `refusal` and `Ok(None)` when `refusal` is `Some`, without calling `read`; otherwise `None` and `read()`.
/// The read is skipped after a refusal because reading a refused path can block (a FIFO) or follow a symbolic link,
/// and `check_restore` refuses on the refusal before it looks at the text.
pub(crate) fn cut_pyproject_facts(
    refusal: Option<String>,
    read: impl FnOnce() -> Result<Option<String>, String>,
) -> (Option<String>, Result<Option<String>, String>) {
    match refusal {
        Some(why) => (Some(why), Ok(None)),
        None => (None, read()),
    }
}
