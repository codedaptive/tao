//! `rule_yaml_text`: the text of an opened rule YAML, once its link count shows no other name reaches it.
//!
//! Why `unsafe`: on Windows std gives no link count for an open file, so `link_count` calls kernel32's
//! `GetFileInformationByHandleEx` directly, declared here (no new crate). Its one `unsafe` block holds that one call.

use std::fs::File;
use std::io::Read;

/// The text of `file`, the rule YAML `check` as `open_in_folder` opened it. `Err` is the stderr text. The open
/// file's own link count is read from the handle before and after the read: a count of 0 means the opened file was
/// unlinked or renamed over since the open (on Windows, a file marked for deletion counts 0 too), and is refused as
/// changed while it was opened; a count above 1 is refused because cctao cannot tell where a file's other links are,
/// so a second link is refused even when it is inside the folder too.
pub(crate) fn rule_yaml_text(mut file: File, check: &str) -> Result<String, String> {
    let cannot_read = |err: std::io::Error| format!("cannot read ast-grep rule {check}: {err}");
    only_link(link_count(&file).map_err(cannot_read)?, check)?;
    let mut text = String::new();
    file.read_to_string(&mut text).map_err(cannot_read)?;
    only_link(link_count(&file).map_err(cannot_read)?, check)?;
    Ok(text)
}

/// Refuses a file no name reaches any more (0), or one that some other name, anywhere, reaches too (above 1).
fn only_link(nlink: u64, check: &str) -> Result<(), String> {
    match nlink {
        0 => Err(format!("ast-grep rule {check} changed while it was opened")),
        1 => Ok(()),
        _ => Err(format!(
            "ast-grep rule {check} has more than one hard link: cctao reads a rule YAML only when its folder holds \
             the only link"
        )),
    }
}

/// The open file's link count, from its metadata.
#[cfg(unix)]
fn link_count(file: &File) -> std::io::Result<u64> {
    use std::os::unix::fs::MetadataExt;
    Ok(file.metadata()?.nlink())
}

/// FILE_STANDARD_INFO, as kernel32 fills it; the fields named with `_` are read by no one.
#[cfg(windows)]
#[repr(C)]
struct FileStandardInfo {
    _allocation_size: i64,
    _end_of_file: i64,
    number_of_links: u32,
    delete_pending: u8,
    _directory: u8,
}

/// The FileStandardInfo member of FILE_INFO_BY_HANDLE_CLASS.
#[cfg(windows)]
const FILE_STANDARD_INFO_CLASS: i32 = 1;

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn GetFileInformationByHandleEx(
        file: std::os::windows::io::RawHandle,
        class: i32,
        info: *mut std::ffi::c_void,
        size: u32,
    ) -> i32;
}

/// The open file's link count from its handle, or 0 when the file is marked for deletion: a file removed or renamed
/// over while a handle is open stays readable through that handle until it closes, marked for deletion, and its count
/// alone need not show it.
#[cfg(windows)]
fn link_count(file: &File) -> std::io::Result<u64> {
    use std::os::windows::io::AsRawHandle;
    let mut info =
        FileStandardInfo { _allocation_size: 0, _end_of_file: 0, number_of_links: 0, delete_pending: 0, _directory: 0 };
    // SAFETY: the handle is `file`'s, open for the whole call; `info` is a FILE_STANDARD_INFO-shaped `repr(C)` value
    // that lives past the call, and the size passed is its own, so kernel32 writes only inside it.
    let ok = unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            FILE_STANDARD_INFO_CLASS,
            std::ptr::addr_of_mut!(info).cast(),
            std::mem::size_of::<FileStandardInfo>() as u32,
        )
    };
    if ok == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(if info.delete_pending != 0 { 0 } else { u64::from(info.number_of_links) })
}
