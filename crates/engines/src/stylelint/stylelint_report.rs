use super::{FileReport, report_line};
use procio::Output;

pub(crate) fn stylelint_report(out: &Output) -> Option<Vec<FileReport>> {
    let stderr = String::from_utf8_lossy(&out.stderr);
    serde_json::from_str(report_line(&stderr)?).ok()
}
