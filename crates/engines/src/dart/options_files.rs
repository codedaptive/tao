use super::{include_targets, package_path, pubspec_root};
use crate::cannot_turn_off::CANNOT_TURN_OFF;
use crate::config_missing::config_missing;
use crate::failed::failed;
use crate::is_file_at::is_file_at;
use crate::types::Stop;
use crate::unreadable_why::unreadable_why;
use ports::{FileError, FileKind, Files};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

const OPTIONS: &str = "analysis_options.yaml";

pub(crate) fn options_files(
    folder: &Path,
    top: &Path,
    package_root: &Path,
    files: &dyn Files,
) -> Result<Vec<Vec<(PathBuf, String)>>, Stop> {
    let mut governing: Vec<PathBuf> = folder
        .ancestors()
        .find_map(|dir| options_in(dir, files).transpose())
        .transpose()?
        .into_iter()
        .collect();
    let mut visited = HashSet::from([files.resolve_dir(folder).map_err(|err| unlisted(folder, err))?]);
    nested(folder, &mut visited, &mut governing, files)?;
    governing
        .iter()
        .map(|file| {
            let root = file.parent().map(|dir| pubspec_root(dir, top, files)).transpose()?.flatten();
            let mut chain = Vec::new();
            followed(file, top, root.as_deref().unwrap_or(package_root), false, &mut HashSet::new(), &mut chain, files)?;
            Ok(chain)
        })
        .collect()
}

fn options_in(dir: &Path, files: &dyn Files) -> Result<Option<PathBuf>, Stop> {
    let file = dir.join(OPTIONS);
    Ok(is_file_at(files, &file).map_err(|err| failed(unreadable_why(&file, &err)))?.then_some(file))
}

fn present(path: &Path, files: &dyn Files) -> Result<Option<FileKind>, Stop> {
    match files.read_info(path) {
        Ok(info) => Ok(Some(info.kind)),
        Err(FileError::NotFound) => Ok(None),
        Err(err) => Err(Stop::NotAvailable {
            why: format!("cannot read {} while looking for analysis options files: {err}", path.display()),
        }),
    }
}

fn unlisted(dir: &Path, err: FileError) -> Stop {
    Stop::NotAvailable {
        why: format!("cannot list the folder {} for its analysis options files: {err}", dir.display()),
    }
}

fn nested(dir: &Path, visited: &mut HashSet<PathBuf>, found: &mut Vec<PathBuf>, files: &dyn Files) -> Result<(), Stop> {
    for entry in files.list(dir).map_err(|err| unlisted(dir, err))? {
        if entry.name.as_encoded_bytes().starts_with(b".") {
            continue;
        }
        let path = dir.join(entry.name);
        if present(&path, files)? != Some(FileKind::Folder) {
            continue;
        }
        if visited.insert(files.resolve_dir(&path).map_err(|err| unlisted(&path, err))?) {
            found.extend(options_in(&path, files)?);
            nested(&path, visited, found, files)?;
        }
    }
    Ok(())
}

fn followed(
    file: &Path,
    top: &Path,
    root: &Path,
    declared: bool,
    seen: &mut HashSet<PathBuf>,
    chain: &mut Vec<(PathBuf, String)>,
    files: &dyn Files,
) -> Result<(), Stop> {
    let unread = |err: FileError| {
        if config_missing(&err) {
            Stop::NotAvailable { why: format!("cannot read the analysis options file {}: {err}", file.display()) }
        } else {
            failed(unreadable_why(file, &err))
        }
    };
    let canonical = match files.resolve_file(file) {
        Err(FileError::NotAFile) => files.resolve_dir(file).map_err(|err| match err {
            FileError::NotAFolder => failed(unreadable_why(file, &FileError::NotAFile)),
            err => unread(err),
        })?,
        result => result.map_err(unread)?,
    };
    if !declared && !canonical.starts_with(top) {
        let read_as = if canonical == file { String::new() } else { format!(" (read as {})", canonical.display()) };
        return Err(Stop::Failed {
            code: None,
            stderr: format!(
                "{}{read_as}, outside the repository top, governs what dart reports here and {CANNOT_TURN_OFF}",
                file.display()
            ),
        });
    }
    if !seen.insert(canonical) {
        return Ok(());
    }
    let text = files.read_text(file).map_err(unread)?;
    let targets = include_targets(&text)
        .map_err(|why| Stop::Failed { code: None, stderr: format!("{}: {why}", file.display()) })?;
    for target in targets {
        let declared = declared || target.starts_with("package:");
        followed(&resolved(&target, file, root, files)?, top, root, declared, seen, chain, files)?;
    }
    chain.push((file.to_path_buf(), text));
    Ok(())
}

fn resolved(target: &str, from: &Path, root: &Path, files: &dyn Files) -> Result<PathBuf, Stop> {
    if !target.starts_with("package:") {
        return Ok(crate::joined_unless_rooted::joined_unless_rooted(from.parent().unwrap_or(Path::new("")), target));
    }
    let config = root.join(".dart_tool").join("package_config.json");
    let not_resolved = |what: String| Stop::NotAvailable {
        why: format!(
            "dart cannot resolve the include `{target}` in {}: {what}; run `dart pub get` once in the package, \
             since cctao never fetches packages",
            from.display()
        ),
    };
    if !is_file_at(files, &config).map_err(|err| failed(unreadable_why(&config, &err)))? {
        let what = "the package's dependencies are not fetched (no .dart_tool/package_config.json)";
        return Err(not_resolved(what.into()));
    }
    let json = files.read_text(&config).map_err(|err| failed(unreadable_why(&config, &err)))?;
    package_path(target, &json, &root.join(".dart_tool"), cfg!(windows))
        .ok_or_else(|| not_resolved(format!("{} does not resolve it", config.display())))
}
