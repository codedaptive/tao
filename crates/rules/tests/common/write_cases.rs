use rules::CaseFile;
use std::fs;
use std::path::Path;

pub fn write_cases(folder: &Path, cases: &[CaseFile]) {
    for case in cases {
        let path = folder.join(&case.path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, case.text).unwrap();
    }
}
