use super::{code_of, finding_of};

pub(crate) fn vulture_answered(stdout: &str, checks: &[&str]) -> usize {
    let mut count = 0;
    for line in stdout.split_inclusive('\n') {
        let text = line.lines().next().unwrap_or_default();
        if text.is_empty() {
            continue;
        }
        let Some(code) = finding_of(text).and_then(|(_, _, what)| code_of(what)) else {
            return 0;
        };
        if checks.contains(&code) {
            count += line.chars().count();
        }
    }
    count
}
