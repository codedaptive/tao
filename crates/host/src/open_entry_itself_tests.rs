// codechi:test zit
use crate::device_io_control::DeviceIoControl;
use crate::open_entry_itself::open_entry_itself;
use crate::opened::Opened;
use crate::wof_fixture::Fixture;
use crate::wof_probe::wof_probe;
use crate::wof_seen::WofSeen;
use crate::Disk;
use ports::Files;
use std::fs;
use std::io::{Read, Write};
use std::os::windows::io::AsRawHandle;
use std::ptr;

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

fn skip(reason: &str) {
    writeln!(std::io::stderr(), "SKIP WOF: {reason}").unwrap();
}

#[test]
fn a_wof_backed_file_is_opened_as_windows_reports_it() {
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
    // SAFETY: The synchronous file, exact-size backing input and count stay live; no output buffer.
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
    let staging_error = (result == 0).then(std::io::Error::last_os_error);
    drop(file);
    let assert_contents = |read: &mut fs::File| {
        let mut text = String::new();
        read.read_to_string(&mut text).unwrap();
        assert_eq!(text, contents);
    };
    match (staging_error, wof_probe(&path)) {
        (
            Some(error),
            Err(seen) | Ok(WofSeen::Unproven(seen) | WofSeen::Untagged(seen)),
        ) => {
            skip(&format!("staging failed: {error}; {seen}"));
            let Opened::Entry { mut read, held: None } = open_entry_itself(&path).unwrap() else {
                panic!("expected one handle for a plain file after staging failed: {seen}");
            };
            assert_contents(&mut read);
        }
        (None, Err(seen)) => panic!("WOF probe could not open the staged file: {seen}"),
        (None, Ok(WofSeen::Unproven(seen))) => {
            assert!(matches!(open_entry_itself(&path), Ok(Opened::Entry { .. })));
            skip(&seen);
        }
        (_, Ok(WofSeen::Tagged(seen))) => {
            let Opened::Entry { mut read, held: Some(held) } = open_entry_itself(&path).unwrap() else {
                panic!("expected both handles for a WOF file: {seen}");
            };
            assert_contents(&mut read);
            drop(read);
            assert!(fs::remove_file(&path).is_err());
            drop(held);
        }
        (None, Ok(WofSeen::Untagged(seen))) => {
            let Opened::Entry { mut read, held: None } = open_entry_itself(&path).unwrap() else {
                panic!("expected one handle for a WOF file Windows shows untagged: {seen}");
            };
            assert_contents(&mut read);
        }
    }
}
