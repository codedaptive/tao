//! `run_uninstall`: `cctao uninstall` from the imports to put back and the install record to the exit code (S-32;
//! SPEC-engine-settings, 3).
//!
//! `failed`, the two lines it writes on a failure, is unit-tested in the sibling run_uninstall_tests.rs; the disk steps
//! it runs are covered by the zone integration target `tests/install` (uninstall.rs) on a temporary home folder. The
//! removal order is the pure `uninstall_order`, which has its own unit tests. Putting the imports back first
//! (`restore_open_imports`) is covered by the ZIT integration/uninstall_restore_tests.rs.

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::Path;

use crate::install::{
    apply_uninstall, check_state_folders, parse_record, read_record_text, recheck_state_folders, remove_running_binary,
    uninstall_order,
};
use crate::{InstallHost, InstallPaths, RecordEntry};

use super::leftover_folders_next::leftover_folders_next;
use super::now_secs::now_secs;
use super::outside_copy_next::outside_copy_next;
use super::record_by_hand_next::record_by_hand_next;
use super::restore_open_imports::restore_open_imports;

/// Removes what the record at `.local/state/cctao/installed` names (`apply_uninstall`: files by path, folders install
/// made once they are empty), one line on `out` per removal, in `uninstall_order`'s two stages. The first removes the
/// files, the folders that do not hold the record and then the record itself; the second removes the folders that
/// hold the record. No record: nothing is removed, a line on `out` says so, and it returns 0.
/// The `next:` line on a failure depends on what is gone by then:
/// - a file before the running binary (`host.exe`): run uninstall again (`AGAIN`);
/// - the running binary itself (`remove_running_binary`, which on Windows moves it into the temporary folder when it
///   cannot be deleted): `outside_copy_next` on Windows, else `AGAIN`;
/// - after the binary, before the record is gone: `record_by_hand_next`, naming the record and every recorded folder
///   still there (`left_folders`), first stage then second;
/// - after the record is gone: `leftover_folders_next`, naming every second-stage folder still there, else the state
///   folder.
/// When the record does not name the running binary, any first-stage failure is `AGAIN`.
/// Once the state folders pass `check_state_folders` (below) and before the record is read, every import of
/// `cctao import ruff` still open in `imports.jsonl` is put back, newest first (`restore_open_imports`, at
/// `now_secs`), a repository no longer there named on `out` and skipped; a refused restore, or an import record that
/// cannot be read, fails the run with `AGAIN`, naming the repository or the record, and nothing is removed.
/// Before the record is read, `check_state_folders` looks at `.local`, `.local/state` and `.local/state/cctao` under
/// the home folder, outermost first, up to the first not there: a symbolic link (on Windows, any reparse point) or
/// anything else that is not a folder fails the run with `AGAIN`, record or not, and nothing is read or removed.
/// The record is read through `read_record_text`, so a symbolic link (on Windows, any reparse point) or anything else
/// that is not a plain file at its path is refused, nothing is removed and nothing it points at is read.
/// `recheck_state_folders` looks at the state folders again after the read, where a refusal is `AGAIN` with nothing
/// removed, and before the record and the folders that hold it are removed, where a refusal has the `next:` line a
/// failure removing the record has and leaves the record and those folders. Returns 0 when done; 1 when a state
/// folder or the record is refused or cannot be read, an import is not put back, or a removal fails, with the
/// `failed` text on `err`. Write errors on `out` and `err` are ignored.
pub fn run_uninstall(host: &InstallHost, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let paths = InstallPaths::under(&host.home);
    let mut looked = match check_state_folders(&host.home, &paths.state_dir) {
        Ok(looked) => looked,
        Err(e) => return failed(&e.to_string(), AGAIN, err),
    };
    if let Err(e) = restore_open_imports(&host.home, now_secs(), out) {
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
    // `uninstall_order` puts the record last of the first stage.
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
