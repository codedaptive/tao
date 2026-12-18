// codechi:test zit
use super::super::regular_file_refusal::regular_file_refusal;
use super::home::Home;
use std::fs;

#[test]
fn refusal_names_the_obstruction() {
    let home = Home::new();
    fs::write(home.0.join("plain"), b"").unwrap();
    for (name, refused) in [("missing", false), ("plain", false), (".", true), #[cfg(unix)] ("plain/child", true)] {
        let path = home.0.join(name);
        let why = regular_file_refusal(&path);
        assert_eq!(why.is_some(), refused, "{name}");
        if let Some(why) = why {
            assert!(why.contains(&path.display().to_string()), "{name}: {why}");
        }
    }
}
