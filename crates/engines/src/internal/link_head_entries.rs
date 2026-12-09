//! `link_head_entries`: the head's ignored entries and nested repositories linked into a base copy. It runs git and
//! writes the real filesystem, so it has no unit-test sibling: its proof is the zone integration tests in
//! tests/base_run.rs.

use crate::compile_database::compile_database;
use crate::failed::failed;
use crate::git_stop::git_stop;
use crate::link_plan::link_plan;
use crate::make_link::make_link;
use crate::own_copy::own_copy;
use crate::types::Stop;
use crate::write_compile_database::write_compile_database;
use ccvcslib::{GitVcs, Vcs};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// At the same relative place in `copy`, each entry `link_plan` takes from ccvcslib's `ignored_folders` and then the
/// paths of `nested_repository_pins` (every nested repository the index records), both asked at the head's top
/// `top`, except where the copy already holds something: its path exists (`symlink_metadata`) and is not an empty
/// folder. An entry the head does not have (nothing at its path, or a link there that leads nowhere) is skipped on
/// every OS: nothing is linked, copied or written, and the copy keeps what the checkout left there. The integration
/// rows in tests/base_run.rs that prove the skip are `missing_nested_repository_is_not_linked_in_the_base_copy`
/// (unix) and `windows_missing_nested_repository_is_not_linked_in_the_base_copy` (Windows). An entry
/// `compile_database` names that is not a folder is written in by `write_compile_database`, its
/// paths under the head's top moved under the copy's, so the base run compiles against the base's files; a file
/// `own_copy` names is copied, so an engine writing it never writes the head's; every other entry is linked
/// (`make_link`) and its link pushed onto `links`. A git error is `git_stop`'s `Stop`; the first entry that cannot be
/// written in, copied or linked is `Failed` with no exit code naming it and the why, the links made before it staying
/// in `links` so they are removed.
pub(crate) fn link_head_entries(top: &Path, copy: &Path, links: &mut Vec<PathBuf>) -> Result<(), Stop> {
    let vcs = GitVcs::default();
    let ignored = vcs.ignored_folders(top).map_err(|err| git_stop(err, procio::which))?;
    // `nested_repository_pins`, not `nested_repositories`: the latter lists with `--recurse-submodules`, which lists a
    // filled-in nested repository's files instead of the repository, so the head's own would never be linked.
    let nested: Vec<String> = vcs
        .nested_repository_pins(top)
        .map_err(|err| git_stop(err, procio::which))?
        .into_iter()
        .map(|pin| pin.path)
        .collect();
    for entry in link_plan(&ignored, &nested, &|entry| holds(&at(copy, entry))) {
        let (target, place) = (at(top, &entry), at(copy, &entry));
        // `exists` follows links, so a dangling head link counts as missing: it leads nowhere an engine could read,
        // and on Windows `make_link` reads its target's metadata and would fail on it.
        if !target.exists() {
            continue;
        }
        if compile_database(&entry) && !target.is_dir() {
            write_compile_database(&target, &place, top, copy)
                .map_err(|err| failed(format!("cannot rewrite {entry} into the base copy: {err}")))?;
            continue;
        }
        if own_copy(&entry) && target.is_file() {
            copy_in(&target, &place)
                .map_err(|err| failed(format!("cannot copy {entry} into the base copy: {err}")))?;
            continue;
        }
        make_link(&target, &place).map_err(|err| failed(format!("cannot link {entry} into the base copy: {err}")))?;
        links.push(place);
    }
    Ok(())
}

/// `entry`, `/`-separated, at the same relative place under `folder`.
fn at(folder: &Path, entry: &str) -> PathBuf {
    entry.split('/').fold(folder.to_path_buf(), |path, part| path.join(part))
}

/// Whether the copy holds something at `path`: an entry that is not an empty folder; a folder that cannot be read
/// counts as holding something.
fn holds(path: &Path) -> bool {
    match fs::symlink_metadata(path) {
        Err(_) => false,
        Ok(meta) if meta.is_dir() => fs::read_dir(path).map_or(true, |mut inside| inside.next().is_some()),
        Ok(_) => true,
    }
}

/// The file `target` copied to `place`, its missing parent folders created first.
fn copy_in(target: &Path, place: &Path) -> io::Result<()> {
    if let Some(parent) = place.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(target, place).map(|_| ())
}
