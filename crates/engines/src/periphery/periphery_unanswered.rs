use serde::Deserialize;
use serde_json::value::RawValue;

#[derive(Deserialize)]
struct Scanned {
    hints: Vec<String>,
}

pub(crate) fn periphery_unanswered(stdout: &str, checks: &[&str]) -> usize {
    if checks.contains(&"all") {
        return 0;
    }
    let Ok(output) = serde_json::from_str::<Vec<&RawValue>>(stdout) else {
        return 0;
    };
    let mut count = 0;
    for raw in output {
        let Ok(item) = serde_json::from_str::<Scanned>(raw.get()) else {
            return 0;
        };
        if !item.hints.iter().any(|hint| checks.contains(&hint.as_str())) {
            count += raw.get().chars().count();
        }
    }
    count
}
