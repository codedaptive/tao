pub(crate) fn report_line(stderr: &str) -> Option<&str> {
    stderr.lines().rev().map(str::trim).find(|line| line.starts_with('['))
}
