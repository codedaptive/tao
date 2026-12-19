use std::fs::File;

pub(crate) enum Opened {
    Link,
    Entry { read: File, held: Option<File> },
}
