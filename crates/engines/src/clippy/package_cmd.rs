use crate::cargo_metadata::{cargo_metadata_cmd, parse_cargo_metadata, CargoPackage};
use crate::host::Host;
use crate::parse_failed::parse_failed;
use crate::ran::ran;
use crate::types::Stop;
use ports::{Cmd, Files};
use rules::{RelPath, NO_FILE_UNDER_PATHS_WHY};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub(crate) fn package_cmd(mut cmd: Cmd, root: &Path, folder: &Path, host: &Host) -> Result<Cmd, Stop> {
    if host.only.is_empty() {
        return Ok(cmd);
    }
    let out = ran(&cargo_metadata_cmd(root, None), host)?;
    let packages = parse_cargo_metadata(&out).map_err(|err| parse_failed(&out, err))?;
    let names = package_names(&packages, folder, host.only, host.ports.files);
    if names.is_empty() {
        return Err(Stop::NoFiles { why: NO_FILE_UNDER_PATHS_WHY.to_string() });
    }
    let at = cmd.args.iter().position(|arg| arg == "--").unwrap_or(cmd.args.len());
    cmd.args.splice(at..at, names.into_iter().flat_map(|name| [OsString::from("-p"), OsString::from(name)]));
    Ok(cmd)
}

fn package_names(packages: &[CargoPackage], folder: &Path, only: &[RelPath], files: &dyn Files) -> Vec<String> {
    let folders: Vec<(PathBuf, &CargoPackage)> = packages
        .iter()
        .filter_map(|package| {
            let manifest = files.resolve_file(&package.manifest).unwrap_or_else(|_| package.manifest.clone());
            manifest.parent().map(|dir| (dir.to_path_buf(), package))
        })
        .collect();
    let mut names: Vec<String> = Vec::new();
    for entry in only {
        let path = folder.join(entry.as_str());
        let above = folders.iter().filter(|(dir, _)| path.starts_with(dir));
        let nearest = above.max_by_key(|(dir, _)| dir.components().count());
        let below = folders.iter().filter(|(dir, _)| dir.starts_with(&path));
        for (_, package) in nearest.into_iter().chain(below).filter(|(_, package)| package.default) {
            if !names.contains(&package.name) {
                names.push(package.name.clone());
            }
        }
    }
    names
}
