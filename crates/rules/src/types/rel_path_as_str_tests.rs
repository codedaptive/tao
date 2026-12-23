// codechi:test zut

use super::RelPath;

#[test]
fn returns_the_path_text() {
    assert_eq!(RelPath::new("Sources/App/Main.swift").as_str(), "Sources/App/Main.swift");
}
