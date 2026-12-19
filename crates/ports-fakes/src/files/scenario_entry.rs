#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScenarioEntry {
    File(Vec<u8>),
    Folder,
    Link(String),
}
