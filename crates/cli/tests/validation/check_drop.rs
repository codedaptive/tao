//! `Drop for Check`: writes the case's part of the report when its test ends.

use std::fs;

use crate::check::Check;

impl Drop for Check {
    /// Writes `### <case>`, the setup, what the case saw and its Result to the part file: FAIL when the test is
    /// panicking, else `OFF <platform> (<why>)` when `off` was called, else NOT RUN when `not_run` was called, else
    /// PASS. An OFF case that saw nothing says it was kept off this platform. Writes nothing when there is no part
    /// file.
    fn drop(&mut self) {
        let Some(part) = &self.part else { return };
        let panicked = std::thread::panicking();
        let result = match (panicked, &self.off, &self.not_run) {
            (true, _, _) => "FAIL".to_string(),
            (false, Some(why), _) => format!("OFF {} ({why})", platform()),
            (false, None, Some(why)) => format!("NOT RUN ({why})"),
            (false, None, None) => "PASS".to_string(),
        };
        let saw = if !self.saw.is_empty() {
            format!("Saw:\n\n```text\n{}\n```", self.saw.join("\n"))
        } else if self.off.is_some() {
            "Saw: nothing; the case is kept off this platform.".to_string()
        } else {
            "Saw: nothing; the case ended before cctao answered.".to_string()
        };
        let mut text = format!("### {}\n\nSet up: {}\n\n{saw}\n\n", self.case, self.setup);
        if panicked {
            text.push_str("The test panicked; its output on the terminal says why.\n\n");
        }
        text.push_str(&format!("Result: {result}\n"));
        // A panic here, while the test is already panicking, would abort the whole run, so a write error is only
        // printed; scripts/accept.sh then shows this case NOT RUN, with no result recorded.
        if let Err(e) = fs::write(part, text) {
            eprintln!("accept: could not write {}: {e}", part.display());
        }
    }
}

/// The platform an OFF result names, one of the three SPEC-accept gives: `macos`, `windows` or `linux`.
fn platform() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(windows) {
        "windows"
    } else {
        "linux"
    }
}
