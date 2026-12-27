use super::json_controls::json_controls;
use crate::{next_step, problem_line, problems_json};
use serde_json::json;
use std::io::Write;
use std::path::Path;

pub(crate) fn write_problems(path: &Path, problems: &[rules::Problem], json: bool, out: &mut dyn Write) -> u8 {
    let fix = format!("fix each problem listed for {}", path.display());
    let next = next_step(2, Some(&fix), path, &[], json, false);
    if json {
        let mut value = problems_json(path, problems);
        if let Some(object) = value.as_object_mut() {
            object.insert("exit".to_string(), json!(2));
            object.insert("next".to_string(), json!(next));
        }
        let _ = writeln!(out, "{}", json_controls(&value.to_string()));
    } else {
        let lines: String = problems.iter().map(|p| problem_line(path, p) + "\n").collect();
        let _ = writeln!(out, "{lines}next: {next}");
    }
    2
}
