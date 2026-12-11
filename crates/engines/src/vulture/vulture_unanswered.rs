use super::VULTURE_KINDS;

pub(crate) fn vulture_unanswered(stdout: &str, checks: &[&str]) -> usize {
    let mut count = 0;
    for line in stdout.split_inclusive('\n') {
        let text = line.trim_end_matches(['\r', '\n']);
        if text.is_empty() {
            continue;
        }
        let Some(code) = code_of(text) else {
            return 0;
        };
        if !checks.contains(&code) {
            count += line.chars().count();
        }
    }
    count
}

fn code_of(text: &str) -> Option<&'static str> {
    let (rest, confidence) = text.strip_suffix("% confidence)")?.rsplit_once(" (")?;
    if confidence.is_empty() || !confidence.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let what = rest.match_indices(':').find_map(|(at, _)| {
        let after = &rest[at + 1..];
        let digits = after.bytes().take_while(u8::is_ascii_digit).count();
        after[..digits].parse::<u32>().ok()?;
        after[digits..].strip_prefix(": ")
    })?;
    VULTURE_KINDS.iter().find(|(_, starts)| starts.iter().any(|start| what.starts_with(start))).map(|(code, _)| *code)
}
