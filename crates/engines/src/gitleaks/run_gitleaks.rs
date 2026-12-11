//! `run_gitleaks`: gitleaks' flow for one rule: a guard against exceptions outside the rule file, then the standard
//! flow once per path scanned (the folder, or each path a check is given), with the rule's config kept and stderr cut
//! to errors.

use super::{error_lines, gitleaks_sources, settings_held, suppression_why};
use crate::entry::{run_plain, Entry};
use crate::host::Host;
use crate::operand::operand;
use crate::types::{Hit, Stop};
use procio::{Cmd, Output, ProcError};
use rules::{RelPath, Rule};
use std::cell::Cell;
use std::ffi::OsString;
use std::path::Path;

/// The config gitleaks reads from the path it scans when it is given none.
const CONFIG: &str = ".gitleaks.toml";

/// First the guard: when `suppression_why(folder, rule.config)` finds an allowlist in the config gitleaks would read
/// (or a file it extends), such a config that does not parse, or a `.gitleaksignore` that lists anything, the rule is
/// `Failed` with no exit code and that why, and nothing runs. Refusal and availability settle before any flow, so a
/// refused check is `Failed` and an absent gitleaks is `NotOnPath`, whatever the config holds; an unknown rule id
/// under such a config reads `Failed`, since gitleaks never runs to say so.
///
/// Then the sources: `.` alone, the folder as a whole, when `host.only` is empty or `settings_held` says a path holds a
/// `.gitleaks.toml` or `.gitleaksignore` of its own (the run over the folder, whose findings `rule_run_of` cuts to the
/// paths); else the paths `gitleaks_sources` gives. For each source in order, `run_plain` with the command's trailing
/// `.` replaced by the source as an operand (`operand`: `./<path>`, so a name starting with `-` is never read as an
/// option; `.` stays `.`), so gitleaks scans that path and names each finding from the folder; the first run
/// that stops ends the rule, and the hits of every run are the rule's. A narrowed run with no config of the rule's
/// own is given `--config=.gitleaks.toml` when the folder holds one: gitleaks reads `.gitleaks.toml` from the path it
/// scans, so without it a path's run would not read the folder's config the run over the folder reads.
///
/// Each `run_plain` runs over a host whose `run` removes GITLEAKS_CONFIG and GITLEAKS_CONFIG_TOML from every command,
/// so a caller's environment cannot replace the rule's config, and replaces the stderr of the Output `host.run` returns
/// with its `error_lines`, so every stderr cctao can print for the rule (a Failed rule's, an unknown id's words) holds
/// error lines only. The runs are counted raw: `check_run` counts the cleaned Output, so once the runs end, whatever
/// their result, `host.raw_chars` is set to the sum of the raw stdout's plus raw stderr's characters (lossy UTF-8, as
/// `check_run` counts) of every command that ran. `on_path`, `base` and `only` are `host`'s.
pub(crate) fn run_gitleaks(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    if let Some(stderr) = suppression_why(folder, rule.config.as_deref()) {
        return Err(Stop::Failed { code: None, stderr });
    }
    let narrowed = (!host.only.is_empty() && !settings_held(folder, host.only)).then(|| gitleaks_sources(host.only));
    let rule = match &narrowed {
        Some(_) if rule.config.is_none() && folder.join(CONFIG).is_file() => {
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
        run_plain(entry, &rule, folder, &Host { run: &run, on_path: host.on_path, raw_chars: host.raw_chars, skipped: host.skipped, base: host.base, only: host.only })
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
