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
            reparse_points: Default::default(),
            fifos: Default::default(),
            temp: temp.clone(),
            counter: Default::default(),
            identities: Default::default(),
            modes: Default::default(),
            write_new_modes: Default::default(),
            next_identity: Default::default(),
            calls: Default::default(),
            depth: Default::default(),
            applied: Default::default(),
            failing: Default::default(),
            short_writes: Default::default(),
            changes: Default::default(),
        }
        .with_folder(temp)
    }
}
