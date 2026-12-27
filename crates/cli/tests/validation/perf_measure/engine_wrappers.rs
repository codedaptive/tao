use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use super::engine_programs::engine_programs;
use super::wrapper_script::wrapper_script;
use crate::cctao_path_folder::cctao_path_folder;

pub fn engine_wrappers(dir: &Path, log: &Path) -> Vec<String> {
    fs::create_dir(dir).expect("cannot measure: create engine wrappers folder");
    let perl = cctao_path_folder("perl").expect("cannot measure: no perl for the engine wrappers");
    let log = log.display().to_string();
    for path in [&perl, &log, &dir.display().to_string()] {
        assert!(!path.contains('\''), "cannot measure: quote in path {path}");
    }
    let mut wrapped = Vec::new();
    for program in engine_programs() {
        let Some(folder) = cctao_path_folder(&program) else { continue };
        let real = Path::new(&folder).join(&program);
        let real = real.display().to_string();
        assert!(!folder.contains('\''), "cannot measure: quote in path {real}");
        let script = wrapper_script(&perl, &real, &log, &program);
        let wrapper = dir.join(&program);
        fs::write(&wrapper, script).expect("cannot measure: write engine wrapper");
        fs::set_permissions(wrapper, fs::Permissions::from_mode(0o755)).expect("cannot measure: chmod engine wrapper");
        wrapped.push(program);
    }
    wrapped
}
