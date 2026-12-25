pub(crate) const STDERR_TAIL_LINES: usize = 20;

pub(crate) fn stderr_tail(stderr: &str, errors: &[String]) -> String {
    let mut lines: Vec<&str> = stderr.lines().collect();
    lines.drain(..lines.len().saturating_sub(STDERR_TAIL_LINES));
    lines.extend(errors.iter().map(String::as_str));
    lines.join("\n")
}
