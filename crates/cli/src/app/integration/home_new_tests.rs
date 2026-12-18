// codechi:test zit
use super::home::Home;

#[test]
fn live_homes_are_distinct_empty_directories() {
    let first = Home::new();
    let second = Home::new();
    assert_ne!(first.0, second.0);
    for home in [first, second] {
        assert!(home.0.read_dir().unwrap().next().is_none());
    }
}
