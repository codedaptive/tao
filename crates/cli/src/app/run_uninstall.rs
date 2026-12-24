use std::io::{self, Write};
use std::path::Path;

use crate::install::{
    apply_uninstall, check_state_folders, look_folder, open_record, parse_record, read_record_text,
    recheck_state_folders, remove_running_binary, uninstall_order, FolderLook,
};
use crate::{InstallHost, InstallPaths, RecordEntry};

use super::left_folders::left_folders;
use super::leftover_folders_next::leftover_folders_next;
use super::outside_copy_next::outside_copy_next;
use super::record_by_hand_next::record_by_hand_next;
use super::restore_open_imports::restore_open_imports;

pub fn run_uninstall(
    host: &InstallHost,
    clock: &dyn ports::Clock,
    files: &dyn ports::Files,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    super::report_to::report_to(out, err, |out, err| {
        run_uninstall_with(host, clock, files, &look_folder, out, err)
    })
}

pub(crate) fn run_uninstall_with(
    host: &InstallHost,
    clock: &dyn ports::Clock,
    files: &dyn ports::Files,
    look: &dyn Fn(&Path) -> io::Result<FolderLook>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let paths = InstallPaths::under(&host.home);
    let mut looked = match check_state_folders(&host.home, &paths.state_dir, look) {
        Ok(looked) => looked,
        Err(e) => return failed(&e.to_string(), AGAIN, err),
    };
    if let Err(e) = restore_open_imports(files, &host.home, clock.wall_secs(), out) {
        return failed(&e, AGAIN, err);
    }
    let text = match read_record_text(&paths.record, open_record) {
        Ok(Some(text)) => text,
        Ok(None) => {
            let _ = writeln!(out, "nothing to remove: no install record at {}", paths.record.display());
            return 0;
        }
        Err(e) => return failed(&e.to_string(), AGAIN, err),
    };
    if let Err(e) = recheck_state_folders(&mut looked, look) {
        return failed(&e.to_string(), AGAIN, err);
    }
    let (first, second) = uninstall_order(&parse_record(&text), &paths.record, &host.exe);
    let (entries, record) = first.split_at(first.len() - 1);
    let running = entries.iter().position(|entry| *entry == RecordEntry::File(host.exe.clone()));
    if let Err(e) = apply_uninstall(&entries[..running.unwrap_or(entries.len())], out) {
        return failed(&e.to_string(), AGAIN, err);
    }
    let by_hand = |rest: &[RecordEntry]| {
        record_by_hand_next(&paths.record, &left_folders(files, rest.iter().chain(&second), None))
    };
    if let Some(at) = running {
        if let Err(e) = remove_running_binary(&host.exe, &std::env::temp_dir(), out) {
            let next = if cfg!(windows) { outside_copy_next(&paths.bin_dir) } else { AGAIN.to_string() };
            return failed(&e.to_string(), &next, err);
        }
        if let Err(e) = apply_uninstall(&entries[at + 1..], out) {
            return failed(&e.to_string(), &by_hand(&entries[at + 1..]), err);
        }
    }
    if let Err(e) = recheck_state_folders(&mut looked, look).and_then(|()| apply_uninstall(record, out)) {
        let next = running.map_or_else(|| AGAIN.to_string(), |at| by_hand(&entries[at + 1..]));
        return failed(&e.to_string(), &next, err);
    }
    match apply_uninstall(&second, out) {
        Ok(()) => 0,
        Err(e) => {
            let left = left_folders(files, &second, Some(paths.state_dir.as_path()));
            failed(&e.to_string(), &leftover_folders_next(&left), err)
        }
    }
}

/// The `next:` line while the record is still there to uninstall again from.
const AGAIN: &str = "Fix the cause above and run cctao uninstall again.";

/// Writes `cctao: cannot uninstall: <what>` and `next: <next>` on `err`; returns 1.
pub(super) fn failed(what: &str, next: &str, err: &mut dyn Write) -> u8 {
    let _ = writeln!(err, "cctao: cannot uninstall: {what}\nnext: {next}");
    1
}
