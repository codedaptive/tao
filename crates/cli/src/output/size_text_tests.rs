// codechi:test zut
//! Unit tests for size_text.rs: each unit, its edges and its rounding.

use super::size_text::size_text;

#[test]
fn size_text_units() {
    for (bytes, expected) in [
        (0, "0 B"),
        (312, "312 B"),
        (1023, "1023 B"),
        (1024, "1 KB"),
        (1535, "1 KB"),
        (1536, "2 KB"),
        (319_488, "312 KB"),
        (1_048_575, "1024 KB"),
        (1_048_576, "1.0 MiB"),
        (1_572_864, "1.5 MiB"),
        (16_777_216, "16.0 MiB"),
        (16_829_645, "16.1 MiB"),
        (u64::MAX, "17592186044416.0 MiB"),
    ] {
        assert_eq!(size_text(bytes), expected, "{bytes}");
    }
}
