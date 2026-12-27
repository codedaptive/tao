use std::fs;

use super::throwaway::Throwaway;

impl Throwaway {
    pub fn new() -> Throwaway {
        let path = std::env::temp_dir().join(format!("cctao-perf-{}", std::process::id()));
        fs::create_dir_all(&path).expect("cannot measure: create temporary folder");
        let mut folder = Throwaway(path);
        folder.0 = fs::canonicalize(&folder.0).expect("cannot measure: resolve temporary folder");
        folder
    }
}
