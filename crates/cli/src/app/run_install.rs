use std::io::{self, Write};
use std::path::Path;

use engines::HOME_VAR;

use crate::install::{
    apply_install, check_state_folders, choose_targets, detect_harnesses, look_folder, make_dirs, parse_record,
    plan_install, read_record_text, recheck_state_folders, record_text, unrecordable_path, FolderLook,
};
use crate::write_through_temp::write_through_temp;
use crate::{Harness, InstallArgs, InstallHost, InstallPaths, RecordEntry};

use super::cannot_write_report::cannot_write_report;
use super::unrecorded_next::unrecorded_next;

pub fn run_install(
    args: &InstallArgs,
    host: &InstallHost,
    files: &dyn ports::Files,
    pick: &mut dyn FnMut(&[Harness]) -> io::Result<Vec<Harness>>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    super::report_to::report_to(out, err, |out, err| {
        run_install_with(args, host, files, pick, &look_folder, out, err)
    })
}

pub(crate) fn run_install_with(
    args: &InstallArgs,
    host: &InstallHost,
    files: &dyn ports::Files,
    pick: &mut dyn FnMut(&[Harness]) -> io::Result<Vec<Harness>>,
    look: &dyn Fn(&Path) -> io::Result<FolderLook>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let paths = InstallPaths::under(&host.home);
    let detected = detect_harnesses(&host.home);
    let (targets, mut notes) = match choose_targets(args, &detected, host.interactive, pick) {
        Ok(selection) => selection,
        Err(e) => return cannot_write_report(&e, err),
    };
    let plan = plan_install(args, host, &targets);
    if let Some(path) = unrecordable_path(&plan, &paths.record) {
        return failed(
            &format!(
                "the path {path:?} is not valid UTF-8 or holds a newline, carriage return or tab, which the install \
                 record cannot hold"
            ),
            &format!(
                "Use a {HOME_VAR}, project folder and binary path that are valid UTF-8 with no newline, carriage \
                 return or tab; then run cctao install again."
            ),
            err,
        );
    }
    notes.extend(plan.notes.iter().cloned());
    for note in &notes {
        let _ = writeln!(out, "{note}");
    }
    let mut looked = match check_state_folders(&host.home, &paths.state_dir, look) {
        Ok(looked) => looked,
        Err(e) => return failed(&e.to_string(), UNREAD, err),
    };
    let mut placed = match read_record(&paths.record) {
        Ok(placed) => placed,
        Err(e) => return failed(&e.to_string(), UNREAD, err),
    };
    if let Err(e) = recheck_state_folders(&mut looked, look) {
        return failed(&e.to_string(), UNREAD, err);
    }
    let earlier = placed.clone();
    let made = make_dirs(&paths.state_dir, &mut placed);
    if let Err(e) = recheck_state_folders(&mut looked, look) {
        return failed(&e.to_string(), &unrecorded_next(&earlier, &placed), err);
    }
    let applied = made.and_then(|()| apply_install(files, &plan, &host.exe, &mut placed, out));
    if let Err(e) = recheck_state_folders(&mut looked, look) {
        return failed(&e.to_string(), &unrecorded_next(&earlier, &placed), err);
    }
    let written = write_through_temp(files, &paths.record, record_text(&placed).as_bytes(), Some(RECORD_MODE));
    match (applied, written) {
        (Ok(()), Ok(())) => 0,
        (Err(e), Ok(())) => failed(&e.to_string(), AGAIN, err),
        (Err(e), Err(_)) | (Ok(()), Err(e)) => failed(&e.to_string(), &unrecorded_next(&earlier, &placed), err),
    }
}

/// The entries of the record at `record`; none when there is no record yet.
fn read_record(record: &Path) -> io::Result<Vec<RecordEntry>> {
    Ok(read_record_text(record)?.map_or_else(Vec::new, |text| parse_record(&text)))
}

/// The mode the install record ends with: it is only read, so 0o644.
const RECORD_MODE: u32 = 0o644;

/// The `next:` line when the record cannot be read, before any step.
const UNREAD: &str = "Fix the cause above and run cctao install again; nothing was placed.";

/// The `next:` line after a disk step fails and the record holding what was placed is written.
const AGAIN: &str = "Fix the cause above and run cctao install again; cctao uninstall removes what was placed.";

/// Writes `cctao: cannot install: <what>` and `next: <next>` on `err`; returns 1.
pub(super) fn failed(what: &str, next: &str, err: &mut dyn Write) -> u8 {
    let _ = writeln!(err, "cctao: cannot install: {what}\nnext: {next}");
    1
}
