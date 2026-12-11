use serde::Deserialize;

#[derive(Deserialize)]
struct Message {
    severity: String,
    code: Option<String>,
}

pub(crate) fn mypy_unanswered(stdout: &str, checks: &[&str]) -> usize {
    let mut count = 0;
    for line in stdout.split_inclusive('\n').filter(|line| !line.trim().is_empty()) {
        let Ok(message) = serde_json::from_str::<Message>(line) else {
            return 0;
        };
        if message.severity != "error" || !message.code.is_some_and(|code| checks.contains(&code.as_str())) {
            count += line.chars().count();
        }
    }
    count
}
