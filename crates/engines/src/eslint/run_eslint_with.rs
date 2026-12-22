use super::{linted_files, parse_eslint};
use crate::entry::{run_plain, Entry};
use crate::host::Host;
use crate::no_file_match::no_file_match;
use crate::types::{Hit, Stop};
use procio::{Cmd, Output};
use rules::{RelPath, Rule};
use std::cell::RefCell;
use std::ffi::OsString;
use std::path::Path;

const NO_LINTED_FILE_WHY: &str =
    "ESLint linted no file in the rule's paths that git lists (its config decides which files it lints)";

pub(crate) fn run_eslint_with(
    listed: &dyn Fn(&Path) -> Result<Option<Vec<RelPath>>, Stop>,
    entry: &Entry,
    rule: &Rule,
    folder: &Path,
    host: &Host,
) -> Result<Vec<Hit>, Stop> {
    let listing = listed(folder)?;
    let rule_arg = serde_json::json!({ rule.check.as_str(): "error" }).to_string();
    let at = entry.args.len() + usize::from(entry.config.is_some() && rule.config.is_some());
    let seen: RefCell<Option<Output>> = RefCell::new(None);
    let run = |cmd: &Cmd| {
        let mut cmd = cmd.clone();
        cmd.args.splice(at..at, [OsString::from("--rule"), OsString::from(&rule_arg)]);
        let got = (host.run)(&cmd);
        *seen.borrow_mut() = got.as_ref().ok().cloned();
        got
    };
    let got = run_plain(entry, rule, folder, &Host { run: &run, on_path: host.on_path, raw_chars: host.raw_chars, skipped: host.skipped, base: host.base, only: host.only });
    let Some(out) = seen.into_inner() else { return got };
    let Some(linted) = linted_files(&out, folder) else { return got };
    match got {
        Ok(hits) => settled(hits, &linted, listing, rule),
        Err(Stop::Failed { code, stderr }) => {
            let stderr = parse_eslint(&out, &rule.check, folder, folder).err().map_or(stderr, |err| err.why);
            Err(Stop::Failed { code, stderr })
        }
        Err(stop) => Err(stop),
    }
}

fn settled(hits: Vec<Hit>, linted: &[RelPath], listing: Option<Vec<RelPath>>, rule: &Rule) -> Result<Vec<Hit>, Stop> {
    let listed = |path: &RelPath| listing.as_ref().is_none_or(|files| files.contains(path));
    if no_file_match(rule, &linted.iter().filter(|path| listed(path)).cloned().collect::<Vec<_>>()) {
        return Err(Stop::NoFiles { why: NO_LINTED_FILE_WHY.to_string() });
    }
    Ok(hits.into_iter().filter(|hit| listed(&hit.path)).collect())
}
