// codechi:test zit
use super::home::Home;
use crate::install::{open_record, read_record_text};
use std::fs;
use std::io::ErrorKind;

#[test]
fn an_unchanged_open_returns_the_text() {
    let home = Home::new();
    let record = home.0.join("record");
    fs::write(&record, "install record\n").unwrap();
    assert_eq!(read_record_text(&record, open_record).unwrap(), Some("install record\n".to_string()));
}

#[cfg(unix)]
#[test]
fn a_file_swapped_in_before_the_open_is_refused() {
    let home = Home::new();
    let record = home.0.join("record");
    let replacement = home.0.join("replacement");
    fs::write(&record, "original").unwrap();
    fs::write(&replacement, "replacement").unwrap();
    let error = read_record_text(&record, |path| {
        fs::rename(&replacement, path)?;
        open_record(path)
    })
    .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Other);
    let message = error.to_string();
    assert!(message.contains(record.to_str().unwrap()), "{message}");
    assert!(message.contains("changed while it was being read"), "{message}");
}

#[cfg(windows)]
#[test]
fn a_directory_swapped_in_before_the_open_is_refused() {
    use std::os::windows::fs::OpenOptionsExt;

    let home = Home::new();
    let record = home.0.join("record");
    fs::write(&record, "original").unwrap();
    let error = read_record_text(&record, |path| {
        fs::remove_file(path)?;
        fs::create_dir(path)?;
        fs::OpenOptions::new().read(true).custom_flags(0x0200_0000).open(path)
    })
    .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Other);
    assert!(error.to_string().contains(record.to_str().unwrap()));
    assert!(error.to_string().contains("changed while it was being read"));
}
