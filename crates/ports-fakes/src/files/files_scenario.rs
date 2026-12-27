use super::ScenarioEntry;

#[derive(Debug, Clone)]
pub struct FilesScenario {
    pub entries: Vec<(String, ScenarioEntry)>,
    pub hard_links: Vec<(String, String)>,
    pub unreadable_folders: Vec<String>,
    pub fifos: Vec<String>,
    pub reparse_points: Vec<String>,
    pub junctions: Vec<String>,
}
