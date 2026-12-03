//! `detekt_code`: detekt's exit code, given back where its Windows start script loses it.

/// The start of the line detekt prints, last, when its findings pass `maxIssues` and it exits 2 (detekt 1.23.8:
/// `Analysis failed with 1 weighted issues.`).
const FAILED_WITH: &str = "Analysis failed with ";

/// `code` as detekt gave it. On Windows (`windows`) detekt runs through its release's `detekt-cli.bat`, which ends
/// every exit but 0 as 1: Actions run 47023893284 (windows-latest) shows exit 1 after detekt printed its findings,
/// wrote its SARIF report and closed with `Analysis failed with 1 weighted issues.`, the line it prints only on its
/// way to exit 2. So there a 1 whose `console` (detekt's stdout and stderr) holds a line starting `FAILED_WITH` and
/// ending ` weighted issues.`, with a report written (`report`), is 2; a 1 without both stays 1, which `parse_detekt`
/// reads as no answer, as it does detekt's own 1 (usage, crash) and 3 (invalid config), which arrive there as 1 too.
/// Every other code, and every code off Windows, is as given.
pub(crate) fn detekt_code(code: Option<i32>, console: &[u8], report: bool, windows: bool) -> Option<i32> {
    let closed = String::from_utf8_lossy(console)
        .lines()
        .map(str::trim_end)
        .any(|line| line.starts_with(FAILED_WITH) && line.ends_with(" weighted issues."));
    match code {
        Some(1) if windows && report && closed => Some(2),
        _ => code,
    }
}
