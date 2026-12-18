// codechi:test zit
use super::home::Home;
use crate::app::file_mode::file_mode;
use std::fs;

#[test]
fn permission_bits() {
    let home = Home::new();
    let path = home.0.join("rules");
    assert_eq!(file_mode(&path).unwrap_err().kind(), std::io::ErrorKind::NotFound, "missing");
    fs::write(&path, "").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o1750)).unwrap();
        assert_eq!(file_mode(&path).unwrap(), 0o750, "unix bits");
    }
    #[cfg(not(unix))]
    assert_eq!(file_mode(&path).unwrap(), 0o644, "portable mode");
}
