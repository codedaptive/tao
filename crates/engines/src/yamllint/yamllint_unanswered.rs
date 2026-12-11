pub(crate) fn yamllint_unanswered(stdout: &str, checks: &[&str]) -> usize {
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

fn code_of(text: &str) -> Option<&str> {
    let (rest, rule) = text.strip_suffix(')')?.rsplit_once(" (")?;
    if rule.is_empty() || !rule.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-') {
        return None;
    }
    let leveled = rest.match_indices(':').find_map(|(at, _)| {
        number(number(&rest[at + 1..])?)?.strip_prefix(" [")
    })?;
    (leveled.starts_with("error] ") || leveled.starts_with("warning] ")).then_some(rule)
}

fn number(text: &str) -> Option<&str> {
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    text[..digits].parse::<u32>().ok()?;
    text[digits..].strip_prefix(':')
}
