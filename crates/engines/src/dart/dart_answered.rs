use super::fields_of;

pub(crate) fn dart_answered(stdout: &str, checks: &[&str]) -> usize {
    let mut count = 0;
    for line in stdout.split_inclusive('\n') {
        let text = line.trim_end_matches(['\r', '\n']);
        if text.is_empty() {
            continue;
        }
        let fields = fields_of(text);
        let [_, _, code, _, number, col, _, _] = &fields[..] else {
            return 0;
        };
        if number.parse::<u32>().is_err() || col.parse::<u32>().is_err() {
            return 0;
        }
        if checks.iter().any(|check| code.eq_ignore_ascii_case(check)) {
            count += line.chars().count();
        }
    }
    count
}
