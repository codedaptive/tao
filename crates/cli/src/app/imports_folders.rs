//! `IMPORTS_FOLDERS`: the folders under the home folder that hold `imports.jsonl`.

/// `.local/state/cctao`, each folder taken under the one before it, the first under the home folder.
pub(crate) const IMPORTS_FOLDERS: [&str; 3] = [".local", "state", "cctao"];
