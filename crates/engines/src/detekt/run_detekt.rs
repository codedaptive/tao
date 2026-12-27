use super::{detekt_args, detekt_layer, detekt_output, detekt_raw_chars, detekt_unlisted, kotlin_files, typed_why};
use crate::is_file_at::is_file_at;
use crate::entry::{run_plain_with, Entry, Plain, TempDir, TempFile};
use crate::operand::operand;
use crate::failed::failed;
use crate::host::Host;
use crate::no_script::no_script;
use crate::types::{Hit, Stop};
use crate::under_only::under_only;
use crate::unreadable_why::unreadable_why;
use ports::{Cmd, Output, ProcError};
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
        Some(config) => Some(crate::joined_unless_rooted::joined_unless_rooted(folder, config)),
        None => {
            let own = folder.join("detekt.yml");
            is_file_at(host.ports.files, &own).map_err(|err| failed(unreadable_why(&own, &err)))?.then_some(own)
        }
    };
    let layer = TempFile::write(host.ports.files, "detekt", "yml", &detekt_layer(&rule.check)).map_err(|err| failed(format!("cannot write detekt's config layer: {err}")))?;
    let report_name = |i: usize| format!("{i:020}.sarif");
    let reports = TempDir::write(host.ports.files, "detekt-report", &report_name(0), "")
        .map_err(|err| failed(format!("cannot make detekt's report file: {err}")))?;
    let args = detekt_args(&kept, config.as_deref(), &layer.path).map_err(failed)?;
    let paths: Vec<_> = kept.iter().map(|path| operand(path)).collect();
    let plain = Plain {
        paths: Some(&paths),
        place: &|i, cmd, batch| {
            let mut cmd = cmd.clone();
            cmd.args.extend(args(batch, &reports.path.join(report_name(i))));
            cmd.env_remove.extend(JAVA_OPTIONS.map(OsString::from));
            cmd
        },
    };
    let console = Cell::new(Vec::new());
    let run = |cmd: &Cmd| -> Result<Output, ProcError> {
        let mut outputs = console.take();
        let out = (host.run)(cmd)?;
        outputs.push(out.stdout.clone());
        console.set(outputs);
        let sarif = cmd.args.windows(2)
            .find(|pair| pair[0] == "--report" && pair[1].as_encoded_bytes().starts_with(b"sarif:"))
            .and_then(|pair| Path::new(&pair[1]).file_name())
            .and_then(|name| host.ports.files.read_bytes(&reports.path.join(name)).ok())
            .filter(|bytes| !bytes.is_empty());
        Ok(detekt_output(out, sarif))
    };
    let result = run_plain_with(entry, rule, folder, &Host { run: &run, ..*host }, &plain);
    let total = console.into_inner().iter().fold(host.raw_chars.get(), |sum, bytes| detekt_raw_chars(sum, bytes));
    host.raw_chars.set(total);
    result
}
