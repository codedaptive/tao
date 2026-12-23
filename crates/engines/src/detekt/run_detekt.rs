use super::{detekt_args, detekt_layer, detekt_output, detekt_raw_chars, detekt_unlisted, kotlin_files, typed_why};
use crate::entry::{run_plain, Entry, TempFile};
use crate::failed::failed;
use crate::host::Host;
use crate::no_script::no_script;
use crate::types::{Hit, Stop};
use crate::under_only::under_only;
use ports::{Cmd, FileKind, Output, ProcError};
use rules::{RelPath, Rule};
use std::cell::Cell;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

const JAVA_OPTIONS: [&str; 3] = ["JAVA_TOOL_OPTIONS", "JDK_JAVA_OPTIONS", "_JAVA_OPTIONS"];

pub(crate) fn run_detekt(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let files = under_only(kotlin_files(folder, host.ports)?, host.only)?;
    if let Some(stop) = no_script(rule, &files) {
        return Err(stop);
    }
    if let Some(stop) = detekt_unlisted(&rule.check) {
        return Err(stop);
    }
    if let Some(why) = typed_why(&rule.check) {
        return Err(Stop::NotAvailable { why });
    }
    let kept: Vec<PathBuf> =
        files.into_iter().filter(|file| rule.applies(&RelPath::from_path(file))).collect();
    let config = match &rule.config {
        Some(config) => Some(folder.join(config)),
        None => Some(folder.join("detekt.yml"))
            .filter(|path| host.ports.files.read_info(path).is_ok_and(|info| info.kind == FileKind::File)),
    };
    let layer = TempFile::write(host.ports.files, "detekt", "yml", &detekt_layer(&rule.check)).map_err(|err| failed(format!("cannot write detekt's config layer: {err}")))?;
    let report = TempFile::write(host.ports.files, "detekt-report", "sarif", "").map_err(|err| failed(format!("cannot make detekt's report file: {err}")))?;
    let args = detekt_args(&kept, config.as_deref(), &layer.path, &report.path).map_err(failed)?;
    let console = Cell::new(None);
    let run = |cmd: &Cmd| -> Result<Output, ProcError> {
        let mut cmd = cmd.clone();
        cmd.args.extend(args.iter().cloned());
        cmd.env_remove.extend(JAVA_OPTIONS.map(OsString::from));
        let out = (host.run)(&cmd)?;
        console.set(Some(out.stdout.clone()));
        let sarif = host.ports.files.read_bytes(&report.path).ok().filter(|bytes| !bytes.is_empty());
        Ok(detekt_output(out, sarif))
    };
    let result = run_plain(entry, rule, folder, &Host { run: &run, ..*host });
    if let Some(bytes) = console.take() {
        host.raw_chars.set(detekt_raw_chars(host.raw_chars.get(), &bytes));
    }
    result
}
