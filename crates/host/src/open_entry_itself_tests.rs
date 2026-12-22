// codechi:test zit
use crate::open_entry_itself::open_entry_itself;
use crate::opened::Opened;
use crate::Disk;
use ports::Files;
use std::ffi::c_void;
use std::fs;
use std::io::Read;
use std::os::windows::io::AsRawHandle;
use std::path::PathBuf;
use std::ptr;

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const FSCTL_SET_EXTERNAL_BACKING: u32 = 0x0009_030C;
const WOF_PROVIDER_FILE: u32 = 2;
const LZX: u32 = 1;

#[repr(C)]
struct ExternalBacking {
    wof_version: u32,
    provider: u32,
    file_provider_version: u32,
    algorithm: u32,
    flags: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn DeviceIoControl(
        device: *mut c_void,
        code: u32,
        input: *const c_void,
        input_len: u32,
        output: *mut c_void,
        output_len: u32,
        returned: *mut u32,
        overlapped: *mut c_void,
    ) -> i32;
}

#[test]
fn a_wof_compressed_file_is_reopened_with_the_reparse_handle_held() {
    let fixture = Fixture(Disk.make_temp_dir("host-wof").unwrap());
    let path = fixture.0.join("data.bin");
    let contents = "abcd".repeat(16384);
    fs::write(&path, &contents).unwrap();
    let file = fs::OpenOptions::new().read(true).write(true).open(&path).unwrap();
    let backing = ExternalBacking {
        wof_version: 1,
        provider: WOF_PROVIDER_FILE,
        file_provider_version: 1,
        algorithm: LZX,
        flags: 0,
    };
    let mut returned = 0;
    let result = unsafe {
        DeviceIoControl(
            file.as_raw_handle(),
            FSCTL_SET_EXTERNAL_BACKING,
            ptr::from_ref(&backing).cast(),
            u32::try_from(std::mem::size_of_val(&backing)).unwrap(),
            ptr::null_mut(),
            0,
            &mut returned,
            ptr::null_mut(),
        )
    };
    assert_ne!(result, 0, "{}", std::io::Error::last_os_error());
    drop(file);

    let Opened::Entry { mut read, held: Some(held) } = open_entry_itself(&path).unwrap() else {
        panic!("expected both handles for a WOF file");
    };
    let mut text = String::new();
    read.read_to_string(&mut text).unwrap();
    assert_eq!(text, contents);
    drop(read);
    assert!(fs::remove_file(&path).is_err());
    drop(held);
}
