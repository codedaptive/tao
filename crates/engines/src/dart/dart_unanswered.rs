pub(crate) fn dart_unanswered(stdout: &str, checks: &[&str]) -> usize {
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
        if !checks.iter().any(|check| code.eq_ignore_ascii_case(check)) {
            count += line.chars().count();
        }
    }
    count
}

fn fields_of(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut field = String::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => field.push(chars.next().unwrap_or('\\')),
            '|' => fields.push(std::mem::take(&mut field)),
            _ => field.push(c),
        }
    }
    fields.push(field);
    fields
}
