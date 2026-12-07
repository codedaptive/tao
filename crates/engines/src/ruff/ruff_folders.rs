//! `ruff_folders`: the folders ruff is given for a check narrowed to paths.

use rules::RelPath;

/// The folders that hold `paths` (relative to the rule file's folder), in order of first appearance: an entry
/// `is_folder` says is a folder stays, any other becomes the folder it lies in (`a/b/c.py` gives `a/b`, a top-level
/// `c.py` gives `.`); each folder once, and none that lies under another kept folder (`.` holds them all). The
/// narrowed command (`narrow_paths`) tells a folder by the disk, the files a narrowed run checked (`package_cut`) by
/// the folder's listing. Ruff applies a config's `include` to the files it finds walking a folder but not to a
/// file it is named, so a named file could be checked that the whole run skips; given folders, it checks what the
/// whole run checks there, and the findings are cut to the paths given afterwards, as for every narrowed run.
pub(crate) fn ruff_folders(paths: Vec<RelPath>, is_folder: impl Fn(&RelPath) -> bool) -> Vec<RelPath> {
    let mut folders: Vec<RelPath> = Vec::new();
    for entry in paths {
        let kept = match entry.as_str().rsplit_once('/') {
            _ if is_folder(&entry) => entry,
            Some((parent, _)) => RelPath::new(parent),
            None => RelPath::new("."),
        };
        if !folders.contains(&kept) {
            folders.push(kept);
        }
    }
    folders.iter().filter(|kept| !folders.iter().any(|other| other != *kept && holds(other, kept))).cloned().collect()
}

/// Whether `outer` holds `inner`: `outer` is `.`, or `inner` lies under it.
fn holds(outer: &RelPath, inner: &RelPath) -> bool {
    let outer = outer.as_str().trim_end_matches('/');
    outer == "." || inner.as_str().strip_prefix(outer).is_some_and(|rest| rest.starts_with('/'))
}
