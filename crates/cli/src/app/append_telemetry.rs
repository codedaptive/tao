use super::first_parent_root::first_parent_root;
use super::CheckWorld;
use crate::home_files::{append_telemetry_line, telemetry_line, TelemetryRun};
use crate::output::version_after_name;
use crate::refusal_overrides::RefusalOverrides;
use report::Report;
use std::path::Path;

pub(crate) fn append_telemetry(
    run: &TelemetryRun,
    report: &Report,
    home: Option<&Path>,
    world: &CheckWorld,
    overrides: &RefusalOverrides,
) {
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
    append_telemetry_line(world.files, Some(home), root.as_str(), &line, world.bound.log_bytes, overrides);
}
