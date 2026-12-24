// codechi:test zut
use crate::job_from::job_from;
use std::io;
use std::os::windows::io::HandleOrNull;

#[test]
fn job_from_cases() {
    let mut failed = Vec::new();
    for (code, expected) in [(5, Some(5)), (87, Some(87))] {
        // SAFETY: HandleOrNull accepts null as the failure sentinel; no live handle is owned.
        let job = unsafe { HandleOrNull::from_raw_handle(std::ptr::null_mut()) };
        if job_from(job, || io::Error::from_raw_os_error(code)).err().and_then(|e| e.raw_os_error()) != expected {
            failed.push(code);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
