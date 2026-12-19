use super::RepoScenario;

impl RepoScenario {
    pub(super) fn ignored_folders(&self) -> Vec<String> {
        let mut folders = Vec::new();
        for (path, _) in &self.ignored {
            if let Some((top, _)) = path.split_once('/') {
                let folder = format!("{top}/");
                if !folders.contains(&folder) {
                    folders.push(folder);
                }
            }
        }
        folders
    }
}
