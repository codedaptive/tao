use super::rule_matches;
use super::sarif_failure::SarifFailure;
use super::sarif_path::sarif_path;
use crate::printed_start::printed_start;
use crate::rel_to_folder::rel_to_folder;
use crate::types::{Hit, ParseError};
use ports::Output;
use serde::Deserialize;
use std::path::Path;

/// A SARIF log: only its runs are read.
#[derive(Deserialize)]
struct Log {
    runs: Vec<Run>,
}

/// One run of a tool: only its results are read; a run with no `results` has none.
#[derive(Deserialize)]
struct Run {
    #[serde(default)]
    results: Vec<SarifResult>,
}

/// One result: its rule id (`ruleId`, else `rule.id`), message text and locations, of which the first is read.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SarifResult {
    rule_id: Option<String>,
    rule: Option<RuleReference>,
    message: Option<Message>,
    #[serde(default)]
    locations: Vec<Location>,
}

#[derive(Deserialize)]
struct RuleReference {
    id: Option<String>,
}

#[derive(Deserialize)]
struct Message {
    text: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Location {
    physical_location: Option<PhysicalLocation>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PhysicalLocation {
    artifact_location: Option<ArtifactLocation>,
    region: Option<Region>,
}

/// The file a location names; any `uriBaseId` is not read, so a relative `uri` is taken as relative to `cwd`.
#[derive(Deserialize)]
struct ArtifactLocation {
    uri: Option<String>,
}

/// Where a result starts: 1-based line and column, as SARIF counts them.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Region {
    start_line: Option<u32>,
    start_column: Option<u32>,
}

pub(crate) fn read_sarif(out: &Output, check: &str, cwd: &Path, folder: &Path) -> Result<Vec<Hit>, SarifFailure> {
    let log: Log = serde_json::from_slice(&out.stdout).map_err(|_| {
        SarifFailure::NotALog(ParseError { why: format!("SARIF output is not a SARIF log: {}", printed_start(out)) })
    })?;
    let windows = cfg!(windows);
    log.runs
        .into_iter()
        .flat_map(|run| run.results)
        .filter(|result| rule_id(result).is_some_and(|id| rule_matches(check, id)))
        .filter_map(|result| hit(result, cwd, folder, windows))
        .collect()
}

fn rule_id(result: &SarifResult) -> Option<&str> {
    result.rule_id.as_deref().or_else(|| result.rule.as_ref()?.id.as_deref())
}

/// The hit for `result`; None when it has no location, `Unplaced` naming the URI and `folder` when its file is not
/// under `folder`.
fn hit(result: SarifResult, cwd: &Path, folder: &Path, windows: bool) -> Option<Result<Hit, SarifFailure>> {
    let physical = result.locations.into_iter().next()?.physical_location?;
    let uri = physical.artifact_location?.uri?;
    let Some(path) = rel_to_folder(cwd, folder, &sarif_path(&uri, windows)) else {
        return Some(Err(SarifFailure::Unplaced(ParseError {
            why: format!("SARIF result names `{uri}`, a path not under the rule folder `{}`", folder.display()),
        })));
    };
    Some(Ok(Hit {
        path,
        line: physical.region.as_ref().and_then(|region| region.start_line),
        col: physical.region.as_ref().and_then(|region| region.start_column),
        what: result.message.and_then(|message| message.text).unwrap_or_default(),
    }))
}
