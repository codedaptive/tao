use super::{detekt_args, detekt_layer, detekt_output, detekt_raw_chars, detekt_unlisted, kotlin_files, typed_why};
use crate::entry::{run_plain, Entry, TempFile};
use crate::failed::failed;
use crate::host::Host;
use crate::no_script::no_script;
use crate::types::{Hit, Stop};
use crate::under_only::under_only;
use procio::{Cmd, Output, ProcError};
use rules::{RelPath, Rule};
use std::cell::Cell;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The JVM's own option variables. A caller's could load an agent into detekt's JVM or change what it prints.
const JAVA_OPTIONS: [&str; 3] = ["JAVA_TOOL_OPTIONS", "JDK_JAVA_OPTIONS", "_JAVA_OPTIONS"];

pub(crate) fn run_detekt(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let files = under_only(kotlin_files(folder)?, host.only)?;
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
        files.into_iter().filter(|file| rule.applies(&RelPath::new(&file.to_string_lossy()))).collect();
    let config = match &rule.config {
        Some(config) => Some(folder.join(config)),
        None => Some(folder.join("detekt.yml")).filter(|path| path.is_file()),
    };
    let layer = TempFile::write("detekt", "yml", &detekt_layer(&rule.check)).map_err(|err| failed(format!("cannot write detekt's config layer: {err}")))?;
    let report = TempFile::write("detekt-report", "sarif", "").map_err(|err| failed(format!("cannot make detekt's report file: {err}")))?;
    let args = detekt_args(&kept, config.as_deref(), &layer.path, &report.path).map_err(failed)?;
    let console = Cell::new(None);
    let run = |cmd: &Cmd| -> Result<Output, ProcError> {
        let mut cmd = cmd.clone();
        cmd.args.extend(args.iter().cloned());
        cmd.env_remove.extend(JAVA_OPTIONS.map(OsString::from));
        let out = (host.run)(&cmd)?;
        console.set(Some(out.stdout.clone()));
        let sarif = std::fs::read(&report.path).ok().filter(|bytes| !bytes.is_empty());
        Ok(detekt_output(out, sarif))
    };
    let result = run_plain(entry, rule, folder, &Host { run: &run, on_path: host.on_path, raw_chars: host.raw_chars, skipped: host.skipped, base: host.base, only: host.only });
    if let Some(bytes) = console.take() {
        host.raw_chars.set(detekt_raw_chars(host.raw_chars.get(), &bytes));
    }
    result
}
