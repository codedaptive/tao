// codechi:test zut
use crate::resumed::resumed;

#[test]
fn resumed_cases() {
    let mut failed = Vec::new();
    for (name, found, expected) in [
        ("found", true, None),
        ("not found", false, Some("no thread of the child process was found to resume")),
    ] {
        if resumed(found).err().map(|error| error.to_string()).as_deref() != expected {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
