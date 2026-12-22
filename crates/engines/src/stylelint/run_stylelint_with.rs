//! `run_stylelint_with`: stylelint's flow for one rule, given the files a lister keeps: each file's config probed, then
//! one check run over them.

use super::{configs_stop, parse_stylelint, stylelint_report};
use crate::entry::{run_plain, Entry, TempFile};
use crate::host::Host;
use crate::no_script::no_script;
use crate::ran::ran;
use crate::types::{Hit, Stop};
use crate::under_only::under_only;
use procio::{Cmd, Output};
use rules::{RelPath, Rule};
use std::cell::RefCell;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub(crate) fn run_stylelint_with(
    sources: &dyn Fn(&Path) -> Result<Vec<PathBuf>, Stop>,
    entry: &Entry,
    rule: &Rule,
    folder: &Path,
    host: &Host,
) -> Result<Vec<Hit>, Stop> {
    let listed = sources(folder)?;
    if let Some(stop) = no_script(rule, &listed) {
        return Err(stop);
    }
    let applies = listed.into_iter().filter(|file| rule.applies(&RelPath::new(&file.to_string_lossy()))).collect();
    let files: Vec<String> =
        under_only(applies, host.only)?.iter().map(|file| file.to_string_lossy().into_owned()).collect();
    let probe = |file: &str| {
        let mut args = vec![OsString::from("--print-config")];
        args.extend(entry.config.zip(rule.config.as_deref()).map(|(option, config)| OsString::from(format!("{option}{config}"))));
        args.push(OsString::from(format!("./{file}")));
        ran(&Cmd { args, cwd: Some(folder.to_path_buf()), ..Cmd::new(entry.program) }, host)
    };
    if let Some(stop) = configs_stop(&files, &rule.check, &probe) {
        return Err(stop);
    }
    let suppressions = TempFile::write(host.ports.files, "stylelint-suppressions", "json", "{}").map_err(|err| Stop::Failed {
        code: None,
        stderr: format!("cannot write stylelint's empty suppressions file: {err}"),
    })?;
    let mut location = OsString::from("--suppress-location=");
    location.push(&suppressions.path);
    let tail: Vec<OsString> =
        std::iter::once(location).chain(files.iter().map(|file| OsString::from(format!("./{file}")))).collect();
    let seen: RefCell<Option<Output>> = RefCell::new(None);
    let run = |cmd: &Cmd| {
        let mut cmd = cmd.clone();
        cmd.args.extend(tail.iter().cloned());
        let got = (host.run)(&cmd);
        *seen.borrow_mut() = got.as_ref().ok().cloned();
        got
    };
    let got = run_plain(entry, rule, folder, &Host { run: &run, ..*host });
    drop(suppressions);
    match (got, seen.into_inner()) {
        (Err(Stop::Failed { code, stderr }), Some(out)) if stylelint_report(&out).is_some() => {
            let stderr = parse_stylelint(&out, &rule.check, folder, folder).err().map_or(stderr, |err| err.why);
            Err(Stop::Failed { code, stderr })
        }
        (got, _) => got,
    }
}
