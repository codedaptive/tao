use crate::device_io_control::DeviceIoControl;
use crate::open_entry_itself::{BACKUP_SEMANTICS, OPEN_REPARSE_POINT, SHARE_READ_WRITE};
use crate::wof_seen::WofSeen;
use std::ffi::c_void;
use std::fs::File;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::ptr;

const INVALID_FILE_ATTRIBUTES: u32 = 0xffff_ffff;
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
const FILE_ATTRIBUTE_TAG_INFO: i32 = 9;
const IO_REPARSE_TAG_WOF: u32 = 0x8000_0017;
const FSCTL_GET_EXTERNAL_BACKING: u32 = 0x0009_0310;

#[repr(C)]
#[derive(Default)]
struct TagInfo {
    attributes: u32,
    reparse_tag: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetFileAttributesW(name: *const u16) -> u32;
    fn GetFileInformationByHandleEx(file: *mut c_void, class: i32, info: *mut c_void, size: u32) -> i32;
    fn GetVolumeInformationByHandleW(
        file: *mut c_void,
        volume_name: *mut u16,
        volume_name_size: u32,
        serial: *mut u32,
        max_component: *mut u32,
        flags: *mut u32,
        fs_name: *mut u16,
        fs_name_size: u32,
    ) -> i32;
}

fn filesystem(file: &File) -> String {
    let mut name = [0u16; 261];
    // SAFETY: The file is live, optional outputs are null and name holds 261 writable UTF-16 units.
    let result = unsafe {
        GetVolumeInformationByHandleW(
            file.as_raw_handle(),
            ptr::null_mut(),
            0,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            name.as_mut_ptr(),
            261,
        )
    };
    if result == 0 {
        return format!("err {}", io::Error::last_os_error());
    }
    let end = name.iter().position(|&unit| unit == 0).unwrap_or(name.len());
    String::from_utf16_lossy(&name[..end])
}

fn external_backing(file: &File) -> io::Result<[u32; 5]> {
    let mut output = [0u32; 5];
    let mut returned = 0;
    // SAFETY: The live file is synchronous; no input, 20 writable output bytes and a live count.
    let result = unsafe {
        DeviceIoControl(
            file.as_raw_handle(),
            FSCTL_GET_EXTERNAL_BACKING,
            ptr::null(),
            0,
            output.as_mut_ptr().cast(),
            20,
            &mut returned,
            ptr::null_mut(),
        )
    };
    if result == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(output)
}

pub(crate) fn wof_probe(path: &Path) -> Result<WofSeen, String> {
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    // SAFETY: wide remains live and ends with a UTF-16 NUL.
    let path_attributes = match unsafe { GetFileAttributesW(wide.as_ptr()) } {
        INVALID_FILE_ATTRIBUTES => format!("err {}", io::Error::last_os_error()),
        value => format!("{value:#010x}"),
    };
    let file = File::options()
        .read(true)
        .share_mode(SHARE_READ_WRITE)
        .custom_flags(OPEN_REPARSE_POINT | BACKUP_SEMANTICS)
        .open(path)
        .map_err(|error| format!("open=err {error} path_attributes={path_attributes}"))?;
    let handle_attributes = match file.metadata() {
        Ok(metadata) => format!("{:#010x}", metadata.file_attributes()),
        Err(error) => format!("err metadata: {error}"),
    };
    let mut tag = TagInfo::default();
    // SAFETY: The live file's class 9 output is a writable C-layout TagInfo of the supplied size.
    let tag_result = unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            FILE_ATTRIBUTE_TAG_INFO,
            ptr::from_mut(&mut tag).cast(),
            u32::try_from(std::mem::size_of::<TagInfo>()).unwrap(),
        )
    };
    let (tag_attributes, reparse_tag) = if tag_result == 0 {
        let error = format!("err {}", io::Error::last_os_error());
        (error.clone(), error)
    } else {
        (format!("{:#010x}", tag.attributes), format!("{:#010x}", tag.reparse_tag))
    };
    let filesystem = filesystem(&file);
    let backing = external_backing(&file);
    let get_external_backing = match &backing {
        Ok(data) => format!("ok {data:?}"),
        Err(error) => format!("err {error}"),
    };
    let line = format!(
        "get_external_backing={get_external_backing} path_attributes={path_attributes} \
         handle_attributes={handle_attributes} tag_attributes={tag_attributes} \
         reparse_tag={reparse_tag} filesystem={filesystem}"
    );
    Ok(match (tag_result != 0, tag.reparse_tag) {
        (true, IO_REPARSE_TAG_WOF) => WofSeen::Tagged(line),
        (true, 0) if backing.is_ok() && tag.attributes & FILE_ATTRIBUTE_REPARSE_POINT == 0 => {
            WofSeen::Untagged(line)
        }
        _ => WofSeen::Unproven(line),
    })
}
