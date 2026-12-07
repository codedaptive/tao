//! `head_top_forms`: the forms a compile database may name the head's top by.

use crate::strip_verbatim_disk::strip_verbatim_disk;
use std::path::{Path, PathBuf};

/// `top` (the head's canonical top) first, then each other form a build tool may have written it in, without
/// duplicates: the plain disk form of a verbatim Windows top (`\\?\C:\...` as `C:\...`), and on macOS a top under
/// `/private/` without the `/private` (macOS's `/var`, `/tmp` and `/etc` are links into `/private`, and a build tool
/// may write either form).
pub(crate) fn head_top_forms(top: &Path) -> Vec<PathBuf> {
    let unprivate = top
        .strip_prefix("/private")
        .ok()
        .filter(|rest| cfg!(target_os = "macos") && !rest.as_os_str().is_empty())
        .map(|rest| Path::new("/").join(rest));
    let mut forms = vec![top.to_path_buf()];
    for form in [Some(strip_verbatim_disk(top)), unprivate].into_iter().flatten() {
        if !forms.contains(&form) {
            forms.push(form);
        }
    }
    forms
}
