use super::fake_files_root::ROOT;
use super::FakeFiles;
use std::path::Path;

impl FakeFiles {
    pub fn new() -> Self {
        let temp = Path::new(ROOT).join("fake-temp");
        Self {
            tree: Default::default(),
            nodes: Default::default(),
            unreadable: Default::default(),
            fifos: Default::default(),
            temp: temp.clone(),
            counter: Default::default(),
        }
        .with_folder(temp)
    }
}
