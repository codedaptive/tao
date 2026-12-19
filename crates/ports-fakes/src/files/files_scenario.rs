use super::ScenarioEntry;

#[derive(Debug, Clone)]
pub struct FilesScenario {
    pub entries: Vec<(String, ScenarioEntry)>,
}
