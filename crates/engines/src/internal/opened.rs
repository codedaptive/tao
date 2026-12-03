//! `Opened`: what `open_entry_itself` found at a Windows path. A plain type with no logic, so it has no unit-test
//! sibling; its proof is the Windows runs of shellcheck/integration/read_head_tests.rs and
//! ast_grep/integration/open_in_folder_tests.rs.

use std::fs::File;

/// An entry opened itself, without delete sharing.
pub(crate) enum Opened {
    /// The entry is a name surrogate, a symbolic link or a junction (std's `is_symlink`). It is never followed.
    Link,
    /// The entry, opened without delete sharing. For a plain entry `read` is the handle on the entry itself and
    /// `held` is `None`. For another reparse point (a OneDrive, compressed or deduplicated entry) `read` is the second
    /// open, followed, and `held` is the first, the handle on the entry itself: while the caller keeps `held`, the
    /// entry at the path cannot be renamed, replaced or removed.
    Entry {
        /// The handle to read and to take metadata from.
        read: File,
        /// The handle on the entry itself, when `read` is not it.
        held: Option<File>,
    },
}
