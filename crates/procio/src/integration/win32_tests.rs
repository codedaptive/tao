// codechi:test zit
use crate::win32;
use std::fs::{self, File};
use std::os::windows::io::{AsRawHandle, OwnedHandle};

#[test]
fn assign_to_job_cases() {
    let job = win32::create_job().unwrap();
    let path = std::env::temp_dir().join(format!("procio-zitw-{}-assign", std::process::id()));
    let file = File::create_new(&path).unwrap();
    let result = win32::assign_to_job(&job, file.as_raw_handle());
    drop(file);
    fs::remove_file(path).unwrap();
    let err = result.unwrap_err();
    assert_eq!(err.raw_os_error(), Some(6), "assign_to_job: {err:?}");
}

#[test]
fn terminate_job_cases() {
    let path = std::env::temp_dir().join(format!("procio-zitw-{}-terminate", std::process::id()));
    let handle = OwnedHandle::from(File::create_new(&path).unwrap());
    let result = win32::terminate_job(&handle);
    drop(handle);
    fs::remove_file(path).unwrap();
    let err = result.unwrap_err();
    assert_eq!(err.raw_os_error(), Some(6), "terminate_job: {err:?}");
}
