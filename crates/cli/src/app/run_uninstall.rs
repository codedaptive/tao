use std::io::{self, Write};
use std::path::Path;

use crate::home_files::read_user_config;
use crate::install::{
    apply_uninstall, check_record, look_folder, open_record, parse_record, read_record_text, remove_running_binary,
    uninstall_order, FolderLook,
};
use crate::{InstallHost, InstallPaths, RecordEntry};

use super::cannot::cannot;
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
    let config = read_user_config(Some(host.home.as_path()).filter(|home| home.is_absolute()));
    let overrides =
        super::read_overrides::read_overrides(files, Some(&host.home), &config, &[], err).unwrap_or_default();
    let through_links = overrides.has(rules::HomeSetting::InstallRecordThroughLinks);
    let mut paths = InstallPaths::under(&host.home);
    let mut recheck = match check_record(&host.home, &mut paths, through_links, look) {
        Ok(recheck) => recheck,
        Err(e) => return cannot("uninstall", &e.to_string(), AGAIN, err),
    };
    if let Err(e) = restore(files, &host.home, through_links, clock.wall_secs(), out) {
        return cannot("uninstall", &e, AGAIN, err);
    }
    let text = match read_record_text(&paths.record, open_record) {
        Ok(Some(text)) => text,
        Ok(None) => {
            let _ = writeln!(out, "nothing to remove: no install record at {}", paths.record.display());
            return 0;
        }
        Err(e) => return cannot("uninstall", &e.to_string(), AGAIN, err),
    };
    if let Err(e) = recheck() {
        return cannot("uninstall", &e.to_string(), AGAIN, err);
    }
    let (first, second) = uninstall_order(&parse_record(&text), &paths.record, &host.exe);
    let (entries, record) = first.split_at(first.len() - 1);
    let running = entries.iter().position(|entry| *entry == RecordEntry::File(host.exe.clone()));
    if let Err(e) = apply_uninstall(&entries[..running.unwrap_or(entries.len())], out) {
        return cannot("uninstall", &e.to_string(), AGAIN, err);
    }
    let by_hand = |rest: &[RecordEntry]| {
        record_by_hand_next(&paths.record, &left_folders(files, rest.iter().chain(&second), None))
    };
    if let Some(at) = running {
        if let Err(e) = remove_running_binary(&host.exe, &std::env::temp_dir(), out) {
            let next = if cfg!(windows) { outside_copy_next(&paths.bin_dir) } else { AGAIN.to_string() };
            return cannot("uninstall", &e.to_string(), &next, err);
        }
        if let Err(e) = apply_uninstall(&entries[at + 1..], out) {
            return cannot("uninstall", &e.to_string(), &by_hand(&entries[at + 1..]), err);
        }
    }
    if let Err(e) = recheck().and_then(|()| apply_uninstall(record, out)) {
        let next = running.map_or_else(|| AGAIN.to_string(), |at| by_hand(&entries[at + 1..]));
        return cannot("uninstall", &e.to_string(), &next, err);
    }
    match apply_uninstall(&second, out) {
        Ok(()) => 0,
        Err(e) => {
            let left = left_folders(files, &second, Some(paths.state_dir.as_path()));
            cannot("uninstall", &e.to_string(), &leftover_folders_next(&left), err)
        }
    }
}

fn restore(
    files: &dyn ports::Files,
    home: &Path,
    through_links: bool,
    now: u64,
    out: &mut dyn Write,
) -> Result<(), String> {
    if !through_links {
        return restore_open_imports(files, home, now, out);
    }
    let Some(root) = crate::home_files::follow_folders(home, &super::imports_folders::IMPORTS_FOLDERS)
        .map_err(|(path, why)| format!("{} {why}", path.display()))?
    else {
        return Ok(());
    };
    let place = super::imports_place::ImportsPlace { root: &root, folders: &[] };
    restore_open_imports(files, place, now, out)
}

const AGAIN: &str = "Fix the cause above and run cctao uninstall again.";
