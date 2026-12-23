//! `append_telemetry`: one `cctao check`'s line in the telemetry file of its repository, under the home folder.
//! Tested in integration/run_check_home_tests.rs
//! (a_check_appends_one_telemetry_line_named_after_the_root_and_prints_the_same) and tests/world/telemetry_real.rs.

use super::first_parent_root::first_parent_root;
use super::CheckWorld;
use crate::home_files::{append_telemetry_line, telemetry_line, TelemetryRun};
use crate::output::version_after_name;
use report::Report;
use std::path::Path;

pub(crate) fn append_telemetry(run: &TelemetryRun, report: &Report, home: Option<&Path>, world: &CheckWorld) {
    let Some(home) = home.filter(|home| !home.as_os_str().is_empty()) else {
        return;
    };
    let Ok(top) = (world.toplevel)(run.folder) else {
        return;
    };
    let at = |n: u64| (world.rev_parse)(&top, &if n == 0 { "HEAD".to_string() } else { format!("HEAD~{n}") });
    let Some((head, root)) = first_parent_root(&at) else {
        return;
    };
    let line = telemetry_line(
        run,
        (world.now)(),
        &version_after_name(env!("CARGO_PKG_VERSION"), env!("CCTAO_COMMIT")),
        head.as_str(),
        report,
    );
    append_telemetry_line(world.files, Some(home), root.as_str(), &line, world.bound.log_bytes);
}
