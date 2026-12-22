use std::ffi::c_void;
use std::fs::File;
use std::io;
use std::os::windows::io::{AsRawHandle, RawHandle};

const FILE_STANDARD_INFO_CLASS: i32 = 1;

#[repr(C)]
#[derive(Default)]
struct FileStandardInfo {
    _allocation_size: i64,
    _end_of_file: i64,
    number_of_links: u32,
    delete_pending: u8,
    _directory: u8,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetFileInformationByHandleEx(file: RawHandle, class: i32, info: *mut c_void, size: u32) -> i32;
}

pub(crate) fn link_count(file: &File) -> io::Result<u64> {
    let mut info = FileStandardInfo::default();
    // SAFETY: file stays open and info is a writable repr(C) FILE_STANDARD_INFO of the supplied size for the call.
    let ok = unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            FILE_STANDARD_INFO_CLASS,
            std::ptr::addr_of_mut!(info).cast(),
            std::mem::size_of::<FileStandardInfo>() as u32,
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(if info.delete_pending != 0 { 0 } else { u64::from(info.number_of_links) })
}
