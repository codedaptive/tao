use super::line_of;

pub(crate) fn yamllint_answered(stdout: &str, checks: &[&str]) -> usize {
    let mut count = 0;
    for line in stdout.split_inclusive('\n') {
        let text = line.lines().next().unwrap_or_default();
        if text.is_empty() {
            continue;
        }
        let Some(code) = line_of(text).map(|found| found.rule) else {
            return 0;
        };
        if checks.contains(&code) {
            count += line.chars().count();
        }
    }
    count
}
