// codechi:test zut
use crate::read_if_linked::read_if_linked;
use ports::FileError;
use std::cell::{Cell, RefCell};
use std::io;

#[test]
fn read_if_linked_checks_link_counts_before_and_after() {
    for (name, counts, refuse, expected, expected_calls) in [
        (
            "count lookup fails",
            vec![Err(io::Error::other("count failed"))],
            true,
            Err(FileError::Other("count failed".to_string())),
            1,
        ),
        ("last link lost", vec![Ok(1), Ok(0)], true, Err(FileError::Changed), 2),
        ("second link added", vec![Ok(1), Ok(2)], true, Err(FileError::HardLinked), 2),
        ("still linked: last link lost", vec![Ok(1), Ok(0)], false, Err(FileError::Changed), 2),
        ("still linked: unlinked before read", vec![Ok(0)], false, Err(FileError::Changed), 1),
        ("still linked: two links read", vec![Ok(2), Ok(2)], false, Ok(b"id: names\n".to_vec()), 2),
        ("still linked: second link added", vec![Ok(1), Ok(2)], false, Ok(b"id: names\n".to_vec()), 2),
        ("single link read", vec![Ok(1), Ok(1)], true, Ok(b"id: names\n".to_vec()), 2),
    ] {
        let counts = RefCell::new(counts.into_iter());
        let calls = Cell::new(0_usize);
        let result = read_if_linked(&mut &b"id: names\n"[..], |reader| {
            assert_eq!(reader.is_empty(), calls.get() == 1, "{name}");
            calls.set(calls.get() + 1);
            counts.borrow_mut().next().expect(name)
        }, refuse);
        assert_eq!(result, expected, "{name}");
        assert_eq!(calls.get(), expected_calls, "{name}");
    }
}
