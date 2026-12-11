//! `WrittenFile`: one file an import wrote, as the import record keeps it.

/// A file the import wrote and its hash, so a restore removes it only while it is unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WrittenFile {
    /// The file's absolute path.
    pub(crate) path: String,
    /// The file's hash, as the import computed it.
    pub(crate) hash: String,
}
