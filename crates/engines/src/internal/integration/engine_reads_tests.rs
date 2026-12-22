// codechi:test zit
use crate::engine_reads::engine_reads;
use crate::entry::TempDir;
use crate::reads_at::ReadsAt;
use rules::{Engine, RelPath, Rule};
use std::fs;

#[test]
fn dart_reads_the_package_and_analysis_options() {
    let package = TempDir::write(&host::Disk, "dart-reads", "pubspec.yaml", "name: sample\n").unwrap();
    let folder = &package.path.canonicalize().unwrap();
    let options = folder.join("analysis_options.yaml");
    fs::write(&options, "linter:\n  rules: [avoid_print]\n").unwrap();
    let at = ReadsAt {
        folder, top: folder, files: &[RelPath::new("main.dart")],
        read: &|path| crate::regular_text::regular_text(path, crate::disk_ports::disk_ports().files),
        fs: crate::disk_ports::disk_ports().files, env: &|_| None,
    };
    let inputs = engine_reads(&Rule::new("lint", Engine::Dart, "avoid_print"), &at);
    fs::remove_file(&options).unwrap();
    assert_eq!(inputs, [folder.join("pubspec.yaml"), options]);
}
