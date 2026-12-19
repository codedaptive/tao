// codechi:test zut
use super::{files_contract, FakeFiles, ScenarioEntry};
use std::path::PathBuf;

#[test]
fn fake_files_contract() {
    files_contract(|scenario| {
        #[cfg(windows)]
        let root = PathBuf::from(r"C:\fake\root");
        #[cfg(not(windows))]
        let root = PathBuf::from("/fake/root");
        let mut files = FakeFiles::new();
        for (name, entry) in &scenario.entries {
            let path = root.join(name);
            files = match entry {
                ScenarioEntry::File(bytes) => files.with_file(path, bytes),
                ScenarioEntry::Folder => files.with_folder(path),
                ScenarioEntry::Link(target) => files.with_link(path, target),
            };
        }
        (files, root)
    });
}
