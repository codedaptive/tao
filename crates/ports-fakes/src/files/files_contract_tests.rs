// codechi:test zut
use super::{files_contract, FakeFiles, ScenarioEntry};
use std::path::PathBuf;

#[test]
fn fake_files_contract() {
    files_contract(true, |scenario| {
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
        for (name, existing) in &scenario.hard_links {
            files = files.with_hard_link(root.join(name), root.join(existing));
        }
        for name in &scenario.unreadable_folders {
            files = files.with_unreadable_folder(root.join(name));
        }
        for name in &scenario.fifos {
            files = files.with_fifo(root.join(name));
        }
        for name in &scenario.reparse_points {
            files = files.with_reparse_point(root.join(name));
        }
        (files, root)
    });
}
