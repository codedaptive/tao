use ports::{Person, RevisionEntryKind};

#[derive(Debug, Clone)]
pub struct RepoScenario {
    pub person: Person,
    pub base_files: Vec<(String, Vec<u8>)>,
    pub base_message: String,
    pub tip_files: Vec<(String, Vec<u8>)>,
    pub tip_message: String,
    pub kinds: Vec<(String, RevisionEntryKind, Vec<u8>)>,
    pub kinds_message: String,
    pub work_files: Vec<(String, Vec<u8>)>,
    pub untracked: Vec<(String, Vec<u8>)>,
    pub ignored: Vec<(String, Vec<u8>)>,
}
