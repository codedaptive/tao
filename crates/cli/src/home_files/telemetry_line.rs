use serde_json::Value;

use super::{TelemetryRun, utc_rfc3339};

pub(crate) fn telemetry_line(
    run: &TelemetryRun,
    unix_secs: u64,
    version: &str,
    head: &str,
    report: &report::Report,
) -> String {
    let folder = Value::String(run.folder.to_string_lossy().into_owned());
    let base = run.base.map_or(Value::Null, |base| Value::String(base.to_owned()));
    let base_mode = serde_json::to_string(&report.base_mode).expect("BaseMode derives Serialize as a unit enum");
    let kind = serde_json::to_string(&run.kind).expect("Kind derives Serialize as a unit enum");
    let paths = serde_json::to_string(run.paths).expect("RelPath derives Serialize as a transparent String");
    let engines = serde_json::to_string(&report.engines)
        .expect("EngineVersion derives Serialize over Engine, optional text and a boolean");
    let rules = serde_json::to_string(&report.record)
        .expect("RuleRecord and RecordFinding derive Serialize over plain JSON fields");
    format!(
        "{{\"format\":1,\"time\":\"{}\",\"version\":{},\"folder\":{folder},\"head\":{},\"base\":{base},\
         \"base_mode\":{base_mode},\"kind\":{kind},\"paths\":{paths},\"exit\":{},\"engines\":{engines},\
         \"rules\":{rules}}}",
        utc_rfc3339(unix_secs),
        Value::String(version.to_owned()),
        Value::String(head.to_owned()),
        run.exit,
    )
}
