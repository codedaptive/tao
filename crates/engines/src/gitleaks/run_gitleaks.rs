use super::{error_lines, gitleaks_sources, settings_held, suppression_why};
use crate::entry::{run_plain, Entry};
use crate::host::Host;
use crate::operand::operand;
use crate::types::{Hit, Stop};
use ports::{Cmd, FileKind, Output, ProcError};
use rules::{RelPath, Rule};
use std::cell::Cell;
use std::ffi::OsString;
use std::path::Path;

const CONFIG: &str = ".gitleaks.toml";

pub(crate) fn run_gitleaks(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let files = host.ports.files;
    if let Some(stderr) = suppression_why(folder, rule.config.as_deref(), files) {
        return Err(Stop::Failed { code: None, stderr });
    }
    let narrowed = (!host.only.is_empty() && !settings_held(folder, host.only, files)).then(|| gitleaks_sources(host.only));
    let rule = match &narrowed {
        Some(_) if rule.config.is_none()
            && files.read_info(&folder.join(CONFIG)).is_ok_and(|info| info.kind == FileKind::File) =>
        {
            Rule { config: Some(CONFIG.to_string()), ..rule.clone() }
        }
        _ => rule.clone(),
    };
    let sources = narrowed.unwrap_or_else(|| vec![RelPath::new(".")]);
    let raw = Cell::new(None);
    let scan = |source: &RelPath| {
        let run = |cmd: &Cmd| -> Result<Output, ProcError> {
            let mut cmd = cmd.clone();
            if let Some(last) = cmd.args.last_mut() {
                *last = operand(Path::new(source.as_str()));
            }
            cmd.env_remove.extend(["GITLEAKS_CONFIG", "GITLEAKS_CONFIG_TOML"].map(OsString::from));
            let out = (host.run)(&cmd)?;
            raw.set(Some(raw.get().unwrap_or(0) + chars(&out.stdout) + chars(&out.stderr)));
            Ok(Output { stderr: error_lines(&out.stderr), ..out })
        };
        run_plain(entry, &rule, folder, &Host { run: &run, ..*host })
    };
    let got = sources.iter().try_fold(Vec::new(), |mut hits, source| {
        hits.extend(scan(source)?);
        Ok(hits)
    });
    if let Some(count) = raw.get() {
        host.raw_chars.set(Some(count));
    }
    got
}

fn chars(bytes: &[u8]) -> usize {
    String::from_utf8_lossy(bytes).chars().count()
}
