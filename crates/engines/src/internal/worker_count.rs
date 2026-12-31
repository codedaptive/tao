use crate::WorkerBound;
use rules::Engine;
use std::ffi::OsStr;

pub(crate) fn worker_count(engine: Engine, value: &OsStr, jobs: usize) -> WorkerBound {
    let count = value.to_str().and_then(|text| text.parse::<usize>().ok()).filter(|count| *count > 0);
    match count {
        None => WorkerBound::Unbounded("caller setting is not a positive count".to_string()),
        Some(count) if engine == Engine::AstGrep => {
            WorkerBound::Unbounded(format!("approximate control set to {count}"))
        }
        Some(count) if count <= jobs => WorkerBound::Limit(count),
        Some(count) => WorkerBound::Unbounded(format!("caller setting {count} exceeds the allowance")),
    }
}
