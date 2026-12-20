// codechi:test zit
use crate::entry::TempDir;
use crate::open_entry_itself::open_entry_itself;
use crate::opened::Opened;
use std::io::Read;

#[test]
fn compressed_file_is_reopened_with_the_reparse_handle_held() {
    let contents = "abcd".repeat(16384);
    let temp = TempDir::write("wof", "data.bin", &contents).unwrap();
    let output = procio::run(&procio::Cmd {
        args: ["/c", "/exe:lzx", "data.bin"].map(Into::into).to_vec(),
        cwd: Some(temp.path.clone()),
        ..procio::Cmd::new("compact.exe")
    }).unwrap();
    assert_eq!(output.code, Some(0));
    let path = temp.path.join("data.bin");
    let Opened::Entry { mut read, held: Some(held) } = open_entry_itself(&path).unwrap() else {
        panic!("expected both handles for a WOF file");
    };
    let mut text = String::new();
    read.read_to_string(&mut text).unwrap();
    assert_eq!(text, contents);
    drop(read);
    assert!(std::fs::remove_file(path).is_err());
    drop(held);
}
