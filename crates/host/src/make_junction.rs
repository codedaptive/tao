use std::ffi::{c_void, OsStr};
use std::fs::{self, OpenOptions};
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::{AsRawHandle, RawHandle};
use std::path::Path;

const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
const FSCTL_SET_REPARSE_POINT: u32 = 0x0009_00A4;
const IO_REPARSE_TAG_MOUNT_POINT: u32 = 0xA000_0003;
const MOUNT_POINT_FIELDS: usize = 8;

#[link(name = "kernel32")]
extern "system" {
    fn DeviceIoControl(
        device: RawHandle,
        code: u32,
        in_buffer: *const c_void,
        in_size: u32,
        out_buffer: *mut c_void,
        out_size: u32,
        returned: *mut u32,
        overlapped: *mut c_void,
    ) -> i32;
}

pub(crate) fn make_junction(target: &Path, link: &Path) -> io::Result<()> {
    fs::create_dir(link)?;
    let made = set_mount_point(target, link);
    if made.is_err() {
        let _ = fs::remove_dir(link);
    }
    made
}

fn set_mount_point(target: &Path, link: &Path) -> io::Result<()> {
    let buffer = mount_point_buffer(target)?;
    let size = u32::try_from(buffer.len()).map_err(|_| too_long())?;
    let folder = OpenOptions::new()
        .write(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
        .open(link)?;
    let mut returned = 0u32;
    // SAFETY: `folder` is a live handle opened for writing; `buffer` is a local of `size` bytes that outlives the
    // call; the output buffer is null with size 0, `returned` is a local, and no overlapped I/O is asked for. The OS
    // keeps none of the pointers after it returns.
    let done = unsafe {
        DeviceIoControl(
            folder.as_raw_handle(),
            FSCTL_SET_REPARSE_POINT,
            buffer.as_ptr().cast(),
            size,
            std::ptr::null_mut(),
            0,
            &mut returned,
            std::ptr::null_mut(),
        )
    };
    match done {
        0 => Err(io::Error::last_os_error()),
        _ => Ok(()),
    }
}

fn mount_point_buffer(target: &Path) -> io::Result<Vec<u8>> {
    let plain = match target.to_str().and_then(|text| text.strip_prefix(r"\\?\")) {
        Some(rest) if matches!(rest.as_bytes(), [letter, b':', b'\\', ..] if letter.is_ascii_alphabetic()) => {
            Path::new(rest)
        }
        _ => target,
    };
    let print: Vec<u16> = plain.as_os_str().encode_wide().collect();
    let substitute: Vec<u16> = OsStr::new(r"\??\").encode_wide().chain(print.iter().copied()).collect();
    let bytes = |units: usize| u16::try_from(units * 2).map_err(|_| too_long());
    let data_len = u16::try_from(MOUNT_POINT_FIELDS + (substitute.len() + 1 + print.len() + 1) * 2)
        .map_err(|_| too_long())?;
    let fields = [data_len, 0, 0, bytes(substitute.len())?, bytes(substitute.len() + 1)?, bytes(print.len())?];
    let mut buffer = IO_REPARSE_TAG_MOUNT_POINT.to_le_bytes().to_vec();
    buffer.extend(fields.iter().flat_map(|field| field.to_le_bytes()));
    let names = substitute.iter().chain(&[0]).chain(&print).chain(&[0]);
    buffer.extend(names.flat_map(|unit| unit.to_le_bytes()));
    Ok(buffer)
}

fn too_long() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, "the junction's target path is too long")
}
