// codechi:test zut
use crate::read_if_single_link::read_if_single_link;
use ports::FileError;
use std::cell::{Cell, RefCell};
use std::io;

#[test]
fn rejects_failed_or_changed_link_counts() {
    for (name, counts, expected, expected_calls) in [
        (
            "count lookup fails",
            vec![Err(io::Error::other("count failed"))],
            Err(FileError::Other("count failed".to_string())),
            1,
        ),
        ("last link lost", vec![Ok(1), Ok(0)], Err(FileError::Changed), 2),
        ("second link added", vec![Ok(1), Ok(2)], Err(FileError::HardLinked), 2),
    ] {
        let counts = RefCell::new(counts.into_iter());
        let calls = Cell::new(0_usize);
        let result = read_if_single_link(&mut &b"id: names\n"[..], |reader| {
            assert_eq!(reader.is_empty(), calls.get() == 1, "{name}");
            calls.set(calls.get() + 1);
            counts.borrow_mut().next().expect(name)
        });
        assert_eq!(result, expected, "{name}");
        assert_eq!(calls.get(), expected_calls, "{name}");
    }
}
