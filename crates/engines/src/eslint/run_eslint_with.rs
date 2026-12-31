use super::{linted_files, parse_eslint};
use crate::entry::{run_plain_with, Entry, Plain};
use crate::with_paths::with_paths;
use crate::host::Host;
use crate::no_file_match::no_file_match;
use crate::types::{Hit, Stop};
use ports::{Cmd, Output, ProcError};
use std::collections::HashSet;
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
    let plain = Plain {
        paths: None,
        place: &|_, cmd, batch| {
            let mut cmd = cmd.clone();
            cmd.args.splice(at..at, [OsString::from("--rule"), OsString::from(&rule_arg)]);
            with_paths(&cmd, batch)
        },
    };
    let seen = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| -> Result<Output, ProcError> {
        let out = (host.run)(cmd)?;
        if cmd.args.iter().any(|arg| arg == "--rule") {
            seen.borrow_mut().push(out.clone());
        }
        Ok(out)
    };
    let got = run_plain_with(entry, rule, folder, &Host { run: &run, ..*host }, &plain);
    let outputs = seen.into_inner();
    match got {
        Ok(hits) => {
            let mut unique = HashSet::new();
            let linted: Vec<_> = outputs.iter().filter_map(|out| linted_files(out, folder)).flatten()
                .filter(|path| unique.insert(path.clone())).collect();
            settled(hits, &linted, listing, rule)
        }
        Err(Stop::Failed { code, stderr }) => {
            let stderr = outputs.last().filter(|out| linted_files(out, folder).is_some())
                .and_then(|out| parse_eslint(out, &rule.check, folder, folder).err()).map_or(stderr, |err| err.why);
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
