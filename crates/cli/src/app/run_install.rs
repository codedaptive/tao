use std::io::{self, Write};
use std::path::Path;

use engines::HOME_VAR;

use crate::home_files::read_user_config;
use crate::install::{
    apply_install, check_record, choose_targets, detect_harnesses, look_folder, make_dirs, open_record, parse_record,
    plan_install, read_record_text, record_text, unrecordable_path, FolderLook,
};
use crate::write_through_temp::write_through_temp;
use crate::{Harness, InstallArgs, InstallHost, InstallPaths, RecordEntry};

use super::cannot::cannot;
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
    let config = read_user_config(Some(host.home.as_path()).filter(|home| home.is_absolute()));
    let overrides =
        super::read_overrides::read_overrides(files, Some(&host.home), &config, &[], err).unwrap_or_default();
    let through_links = overrides.has(rules::HomeSetting::InstallRecordThroughLinks);
    let mut paths = InstallPaths::under(&host.home);
    let detected = detect_harnesses(&host.home);
    let (targets, mut notes) = match choose_targets(args, &detected, host.interactive, pick) {
        Ok(selection) => selection,
        Err(e) => return cannot_write_report(&e, err),
    };
    let plan = plan_install(args, host, &targets);
    if let Some(path) = unrecordable_path(&plan, &paths.record) {
        return cannot(
            "install",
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
    let mut recheck = match check_record(&host.home, &mut paths, through_links, look) {
        Ok(recheck) => recheck,
        Err(e) => return cannot("install", &e.to_string(), UNREAD, err),
    };
    let mut placed = match read_record(&paths.record) {
        Ok(placed) => placed,
        Err(e) => return cannot("install", &e.to_string(), UNREAD, err),
    };
    if let Err(e) = recheck() {
        return cannot("install", &e.to_string(), UNREAD, err);
    }
    let earlier = placed.clone();
    let made = make_dirs(files, &paths.state_dir, &mut placed);
    if let Err(e) = recheck() {
        return cannot("install", &e.to_string(), &unrecorded_next(&earlier, &placed), err);
    }
    let applied = made.and_then(|()| apply_install(files, &plan, &host.exe, &mut placed, out));
    if let Err(e) = recheck() {
        return cannot("install", &e.to_string(), &unrecorded_next(&earlier, &placed), err);
    }
    let written = write_through_temp(files, &paths.record, record_text(&placed).as_bytes(), Some(RECORD_MODE));
    match (applied, written) {
        (Ok(()), Ok(())) => 0,
        (Err(e), Ok(())) => cannot("install", &e.to_string(), AGAIN, err),
        (Err(e), Err(_)) | (Ok(()), Err(e)) => {
            cannot("install", &e.to_string(), &unrecorded_next(&earlier, &placed), err)
        }
    }
}

fn read_record(record: &Path) -> io::Result<Vec<RecordEntry>> {
    Ok(read_record_text(record, open_record)?.map_or_else(Vec::new, |text| parse_record(&text)))
}

/// The mode the install record ends with: it is only read, so 0o644.
const RECORD_MODE: u32 = 0o644;

/// The `next:` line when the record cannot be read, before any step.
const UNREAD: &str = "Fix the cause above and run cctao install again; nothing was placed.";

/// The `next:` line after a disk step fails and the record holding what was placed is written.
const AGAIN: &str = "Fix the cause above and run cctao install again; cctao uninstall removes what was placed.";
