//! `run_uninstall`: `cctao uninstall` from the imports to put back and the install record to the exit code (S-32;
//! SPEC-engine-settings, 3).
//!
//! `failed`, the two lines it writes on a failure, is unit-tested in the sibling run_uninstall_tests.rs; the disk steps
//! it runs are covered by the zone integration target `tests/install` (uninstall.rs) on a temporary home folder. The
//! removal order is the pure `uninstall_order`, which has its own unit tests. Putting the imports back first
//! (`restore_open_imports`) is covered by the ZIT integration/uninstall_restore_tests.rs.

use ports::Clock;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::Path;

use crate::install::{
    apply_uninstall, check_state_folders, parse_record, read_record_text, recheck_state_folders, remove_running_binary,
    uninstall_order,
};
use crate::{InstallHost, InstallPaths, RecordEntry};

use super::leftover_folders_next::leftover_folders_next;
use super::outside_copy_next::outside_copy_next;
use super::record_by_hand_next::record_by_hand_next;
use super::restore_open_imports::restore_open_imports;

pub fn run_uninstall(host: &InstallHost, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let paths = InstallPaths::under(&host.home);
    let mut looked = match check_state_folders(&host.home, &paths.state_dir) {
        Ok(looked) => looked,
        Err(e) => return failed(&e.to_string(), AGAIN, err),
    };
    if let Err(e) = restore_open_imports(&host.home, host::SystemClock::new().wall_secs(), out) {
        return failed(&e, AGAIN, err);
    }
    let text = match read_record_text(&paths.record) {
        Ok(Some(text)) => text,
        Ok(None) => {
            let _ = writeln!(out, "nothing to remove: no install record at {}", paths.record.display());
            return 0;
        }
        Err(e) => return failed(&e.to_string(), AGAIN, err),
    };
    if let Err(e) = recheck_state_folders(&mut looked) {
        return failed(&e.to_string(), AGAIN, err);
    }
    let (first, second) = uninstall_order(&parse_record(&text), &paths.record, &host.exe);
    let (files, record) = first.split_at(first.len() - 1);
    let running = files.iter().position(|entry| *entry == RecordEntry::File(host.exe.clone()));
    if let Err(e) = apply_uninstall(&files[..running.unwrap_or(files.len())], out) {
        return failed(&e.to_string(), AGAIN, err);
    }
    let by_hand = |rest: &[RecordEntry]| record_by_hand_next(&paths.record, &left_folders(rest.iter().chain(&second)));
    if let Some(at) = running {
        if let Err(e) = remove_running_binary(&host.exe, out) {
            let next = if cfg!(windows) { outside_copy_next(&paths.bin_dir) } else { AGAIN.to_string() };
            return failed(&e.to_string(), &next, err);
        }
        if let Err(e) = apply_uninstall(&files[at + 1..], out) {
            return failed(&e.to_string(), &by_hand(&files[at + 1..]), err);
        }
    }
    if let Err(e) = recheck_state_folders(&mut looked).and_then(|()| apply_uninstall(record, out)) {
        let next = running.map_or_else(|| AGAIN.to_string(), |at| by_hand(&files[at + 1..]));
        return failed(&e.to_string(), &next, err);
    }
    match apply_uninstall(&second, out) {
        Ok(()) => 0,
        Err(e) => {
            let mut left = left_folders(&second);
            if left.is_empty() {
                left.push(paths.state_dir.as_path());
            }
            failed(&e.to_string(), &leftover_folders_next(&left), err)
        }
    }
}

/// Every folder in `entries` still there, in their order. A folder counts as left unless `fs::symlink_metadata` says
/// it is not found: one whose state cannot be read is still named, since it may be there.
fn left_folders<'a>(entries: impl IntoIterator<Item = &'a RecordEntry>) -> Vec<&'a Path> {
    entries
        .into_iter()
        .filter_map(|entry| match entry {
            RecordEntry::Dir(dir) => Some(dir.as_path()),
            _ => None,
        })
        .filter(|dir| !matches!(fs::symlink_metadata(dir), Err(e) if e.kind() == ErrorKind::NotFound))
        .collect()
}

/// The `next:` line while the record is still there to uninstall again from.
const AGAIN: &str = "Fix the cause above and run cctao uninstall again.";

/// Writes `cctao: cannot uninstall: <what>` and `next: <next>` on `err`; returns 1.
pub(super) fn failed(what: &str, next: &str, err: &mut dyn Write) -> u8 {
    let _ = writeln!(err, "cctao: cannot uninstall: {what}\nnext: {next}");
    1
}
