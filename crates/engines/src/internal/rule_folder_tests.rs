// codechi:test zut
use crate::fake_top::FAKE_TOP;
use crate::rule_folder::rule_folder;
use ports::FileError;
use ports_fakes::FakeFiles;
use rules::RuleFile;
use std::path::Path;

#[test]
fn rule_folder_cases() {
    let top = Path::new(FAKE_TOP);
    let files = FakeFiles::new().with_file(top.join("config"), b"");
    for (folder, error) in [("config", FileError::NotAFolder), ("missing", FileError::NotFound)] {
        assert_eq!(rule_folder(&RuleFile::new(folder.into()), top, &files), Err(error));
    }
}
