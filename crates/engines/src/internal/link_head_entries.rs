use crate::EnginePorts;

use crate::compile_database::compile_database;
use crate::failed::failed;
use crate::git_stop::git_stop;
use crate::link_plan::link_plan;
use crate::link_into::link_into;
use crate::own_copy::own_copy;
use crate::types::Stop;
use crate::write_compile_database::write_compile_database;
use ports::{FileError, FileKind, Files};
use std::path::{Path, PathBuf};

pub(crate) fn link_head_entries(top: &Path, copy: &Path, links: &mut Vec<PathBuf>, ports: EnginePorts<'_>) -> Result<(), Stop> {
    let EnginePorts { repo: vcs, files, .. } = ports;
    let ignored = vcs.ignored_folders(top).map_err(|err| git_stop(err, ports))?;
    let nested: Vec<String> = vcs
        .nested_repository_pins(top)
        .map_err(|err| git_stop(err, ports))?
        .into_iter()
        .map(|pin| pin.path)
        .collect();
    for entry in link_plan(&ignored, &nested, &|entry| holds(&at(copy, entry), files)) {
        let (target, place) = (at(top, &entry), at(copy, &entry));
        let Ok(info) = files.read_info(&target) else { continue };
        if compile_database(&entry) && info.kind != FileKind::Folder {
            write_compile_database(&target, &place, top, copy, files)
                .map_err(|err| failed(format!("cannot rewrite {entry} into the base copy: {err}")))?;
            continue;
        }
        if own_copy(&entry) && info.kind == FileKind::File {
            copy_in(&target, &place, files)
                .map_err(|err| failed(format!("cannot copy {entry} into the base copy: {err}")))?;
            continue;
        }
        link_into(&target, &place, files).map_err(|err| failed(format!("cannot link {entry} into the base copy: {err}")))?;
        links.push(place);
    }
    Ok(())
}

fn at(folder: &Path, entry: &str) -> PathBuf {
    entry.split('/').fold(folder.to_path_buf(), |path, part| path.join(part))
}

fn holds(path: &Path, files: &dyn Files) -> bool {
    match files.read_link_info(path) {
        Err(_) => false,
        Ok(info) if info.kind == FileKind::Folder => files.list(path).map_or(true, |entries| !entries.is_empty()),
        Ok(_) => true,
    }
}

fn copy_in(target: &Path, place: &Path, files: &dyn Files) -> Result<(), FileError> {
    if let Some(parent) = place.parent() {
        files.make_dir_all(parent)?;
    }
    files.copy_file(target, place)
}
