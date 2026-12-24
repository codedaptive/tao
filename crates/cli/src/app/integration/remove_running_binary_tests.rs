// codechi:test zit
#[cfg(windows)]
#[test]
fn a_failed_temp_name_lookup_is_returned() {
    use super::home::Home;
    use crate::install::remove_running_binary;
    use std::fs;
    use std::io::ErrorKind;
    use std::os::windows::fs::OpenOptionsExt;
    use std::path::Path;

    let home = Home::new();
    let binary = home.0.join("cctao.exe");
    fs::write(&binary, "binary").unwrap();
    let held = fs::OpenOptions::new().read(true).share_mode(0x0000_0001).open(&binary).unwrap();
    let mut out = Vec::new();
    let result = remove_running_binary(&binary, Path::new("bad\0dir"), &mut out);
    let present = binary.is_file();
    drop(held);
    assert_eq!(result.unwrap_err().kind(), ErrorKind::InvalidInput);
    assert!(present);
    assert!(out.is_empty());
}
