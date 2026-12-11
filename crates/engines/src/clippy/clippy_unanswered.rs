use serde::Deserialize;

#[derive(Deserialize)]
struct Record {
    reason: String,
    message: Option<Message>,
}

#[derive(Deserialize)]
struct Message {
    code: Option<Code>,
    #[serde(default)]
    level: String,
    #[serde(default)]
    message: String,
}

#[derive(Deserialize)]
struct Code {
    code: String,
}

pub(crate) fn clippy_unanswered(stdout: &str, checks: &[&str]) -> usize {
    let mut count = 0;
    for line in stdout.split_inclusive('\n').filter(|line| !line.trim().is_empty()) {
        let Ok(record) = serde_json::from_str::<Record>(line) else {
            return 0;
        };
        if record.reason != "compiler-message" {
            continue;
        }
        if !record.message.is_some_and(|message| checks.iter().any(|check| answers(&message, check))) {
            count += line.chars().count();
        }
    }
    count
}

fn answers(message: &Message, check: &str) -> bool {
    let Some(Code { code }) = &message.code else {
        return false;
    };
    let normalized = check.replace('-', "_");
    if matches!(code.as_str(), "E0602" | "renamed_and_removed_lints") {
        let first = message.message.split('`').nth(1);
        if first == Some(check) || first == Some(normalized.as_str()) {
            return false;
        }
    }
    match check {
        "warnings" => message.level == "warning",
        _ => code == &normalized,
    }
}
