// codechi:test zit
use crate::open_entry_with::open_entry_with;
use crate::opened::Opened;
use crate::wof_fixture::Fixture;
use crate::Disk;
use ports::Files;
use std::fs::{self, File};
use std::io::{self, Read};

#[test]
fn open_entry_with_returns_the_metadata_and_reopen_errors() {
    for (name, metadata, expected) in [
        ("metadata fails", Err(io::Error::other("metadata failed")), "metadata failed"),
        ("reopen fails", Ok((false, 0x400)), "reopen failed"),
    ] {
        let fixture = Fixture(Disk.make_temp_dir("host-open-with").unwrap());
        let path = fixture.0.join("data.bin");
        fs::write(&path, b"data").unwrap();
        let first = File::open(path).unwrap();
        match open_entry_with(first, |_| metadata, || Err(io::Error::other("reopen failed"))) {
            Err(e) => assert_eq!(e.to_string(), expected, "{name}"),
            Ok(_) => panic!("{name}: expected an error"),
        }
    }
}

#[test]
fn open_entry_with_decides_by_the_reparse_attribute() {
    for (name, is_link, attributes, expected_calls, expected_held, expected_bytes) in [
        ("link", true, 0, 0, false, None),
        ("plain", false, 0x20, 0, false, Some(&b"first"[..])),
        ("reparse", false, 0x400, 1, true, Some(&b"second"[..])),
    ] {
        let fixture = Fixture(Disk.make_temp_dir("host-open-with").unwrap());
        let first_path = fixture.0.join("first.bin");
        let other_path = fixture.0.join("other.bin");
        fs::write(&first_path, b"first").unwrap();
        fs::write(&other_path, b"second").unwrap();
        let first = File::open(first_path).unwrap();
        let mut calls = 0;
        let opened = open_entry_with(first, |_| Ok((is_link, attributes)), || {
            calls += 1;
            File::open(&other_path)
        }).unwrap();
        assert_eq!(calls, expected_calls, "{name}");
        match (opened, expected_bytes) {
            (Opened::Link, None) => {},
            (Opened::Entry { mut read, held }, Some(expected)) => {
                assert_eq!(held.is_some(), expected_held, "{name}");
                let mut bytes = Vec::new();
                read.read_to_end(&mut bytes).unwrap();
                assert_eq!(bytes, expected, "{name}");
            }
            _ => panic!("{name}: unexpected opened entry"),
        }
    }
}
