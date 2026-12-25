use super::{silenced_cmd, toml_quoted, Silencer};
use crate::ruff::{coded_hits, ruff_selects};
use crate::host::Host;
use crate::ran::ran;
use crate::stop_text::stop_text;
use crate::types::Hit;
use rules::RelPath;
use std::ffi::OsString;
use std::path::Path;

pub(crate) fn glob_paths(
    silencer: &Silencer,
    silenced: &[(String, Hit)],
    folder: &Path,
    only: &[RelPath],
    config: Option<&Path>,
    cwd: &Path,
    host: &Host,
) -> Result<Vec<RelPath>, String> {
    let Some(glob) = &silencer.glob else { return Ok(Vec::new()) };
    let selectors: Vec<&str> = silencer.selectors.iter().map(String::as_str).collect();
    let extra = [OsString::from(format!("--config=lint.per-file-ignores = {{{} = [\"ALL\"]}}", toml_quoted(glob)))];
    let commands = silenced_cmd(&selectors, folder, only, config, cwd, &extra, host.ports.files);
    let mut kept = Vec::new();
    for cmd in commands {
        let out = ran(&cmd, host).map_err(stop_text)?;
        kept.extend(coded_hits(&out, cwd, folder).map_err(|err| err.why)?);
    }
    let mut paths: Vec<RelPath> = Vec::new();
    for (code, hit) in silenced {
        let selected = selectors.iter().any(|selector| ruff_selects(selector, code));
        if selected && !kept.iter().any(|(_, left)| left.path == hit.path) && !paths.contains(&hit.path) {
            paths.push(hit.path.clone());
        }
    }
    Ok(paths)
}
