#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub enum RevisionEntryKind {
    File,
    ExecutableFile,
    Link,
    NestedRepository,
}
