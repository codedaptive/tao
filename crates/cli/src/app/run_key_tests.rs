// codechi:test zut
use super::{fnv1a_64::fnv1a_64, run_key::run_key};
use engines::RuleRun;
use rules::{Engine, RelPath, RuleOutcome};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

#[test]
fn run_key_serializes_fields_and_reads_listed_files() {
    let folder = Path::new("/repo/rules");
    let unknown = RuleRun::new("q".into(), Engine::Ruff, RuleOutcome::Findings(vec![]), Some(400));
    let files = unknown.clone().with_files(vec![RelPath::new("a.py")]);
    let run = files.clone().with_reads(vec![RelPath::new("ruff.toml")]);
    let literal = [
        1, 0, 0, 0, 0, 0, 0, 0, b'q',
        4, 0, 0, 0, 0, 0, 0, 0, b'r', b'u', b'f', b'f',
        1, 0, 0, 0, 0, 0, 0, 0,
        4, 0, 0, 0, 0, 0, 0, 0, b'a', b'.', b'p', b'y',
        0x8c, 0xec, 0x01, 0x86, 0x4c, 0xdc, 0x63, 0xaf,
        1, 0, 0, 0, 0, 0, 0, 0,
        9, 0, 0, 0, 0, 0, 0, 0, b'r', b'u', b'f', b'f', b'.', b't', b'o', b'm', b'l',
        0x25, 0x23, 0x22, 0x84, 0xe4, 0x9c, 0xf2, 0xcb,
    ];
    let paths = RefCell::new(Vec::<PathBuf>::new());
    let read = |path: &Path| {
        paths.borrow_mut().push(path.to_path_buf());
        Ok(if path.ends_with("a.py") { b"a".to_vec() } else { vec![] })
    };
    let key = run_key(&run, folder, &read);
    assert_eq!(key, Some(format!("{:016x}", fnv1a_64(&literal))));
    assert_eq!(paths.borrow().as_slice(), &[folder.join("a.py"), folder.join("ruff.toml")]);
    assert_eq!(run_key(&run, folder, &read), key);
    for changed in ["a.py", "ruff.toml"] {
        let change = |p: &Path| if p.ends_with(changed) { Ok(b"b".to_vec()) } else { read(p) };
        assert_ne!(run_key(&run, folder, &change).unwrap(), *key.as_ref().unwrap(), "{changed}");
        let missing = |p: &Path| if p.ends_with(changed) { Err(std::io::ErrorKind::NotFound.into()) } else { read(p) };
        assert_eq!(run_key(&run, folder, &missing), None, "{changed}");
    }
    let no_read = |_: &Path| panic!("unexpected read");
    assert_eq!(run_key(&unknown.clone().with_reads(vec![]), folder, &no_read), None);
    assert_eq!(run_key(&files, folder, &no_read), None);
    let empty = unknown.with_files(vec![]).with_reads(vec![]);
    let empty_literal = [
        1, 0, 0, 0, 0, 0, 0, 0, b'q', 4, 0, 0, 0, 0, 0, 0, 0, b'r', b'u', b'f', b'f',
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ];
    assert_eq!(run_key(&empty, folder, &no_read), Some(format!("{:016x}", fnv1a_64(&empty_literal))));
    let reads = empty.with_reads(vec![RelPath::new("a.py")]);
    assert_ne!(run_key(&files.with_reads(vec![]), folder, &read).unwrap(), run_key(&reads, folder, &read).unwrap());
}
