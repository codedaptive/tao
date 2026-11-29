use super::{fnv1a_64::fnv1a_64, run_key::run_key};
use engines::RuleRun;
use rules::{Engine, RelPath, RuleOutcome};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

#[test]
fn run_key_serializes_fields_and_reads_listed_files() {
    let folder = Path::new("/repo/rules");
    let run = RuleRun::new("q".into(), Engine::Ruff, RuleOutcome::Findings(vec![]), Some(400))
        .with_files(vec![RelPath::new("a.py")]);
    let literal = vec![
        1, 0, 0, 0, 0, 0, 0, 0, b'q',
        4, 0, 0, 0, 0, 0, 0, 0, b'r', b'u', b'f', b'f',
        4, 0, 0, 0, 0, 0, 0, 0, b'a', b'.', b'p', b'y',
        0x8c, 0xec, 0x01, 0x86, 0x4c, 0xdc, 0x63, 0xaf,
    ];
    let paths = RefCell::new(Vec::<PathBuf>::new());
    let read = |path: &Path| { paths.borrow_mut().push(path.to_path_buf()); Ok(b"a".to_vec()) };
    let key = run_key(&run, folder, &read);
    assert_eq!(key, Some(format!("{:016x}", fnv1a_64(&literal))));
    assert_eq!(paths.borrow().as_slice(), &[folder.join("a.py")]);
    assert_eq!(run_key(&run, folder, &read), key);
    assert_ne!(run_key(&run, folder, &|_| Ok(b"b".to_vec())), key);
    assert_eq!(run_key(&run, folder, &|_| Err(std::io::ErrorKind::NotFound.into())), None);
    let unknown = RuleRun::new("q".into(), Engine::Ruff, RuleOutcome::Findings(vec![]), Some(400));
    assert_eq!(run_key(&unknown, folder, &|_| panic!("unknown files must not be read")), None);
    let empty = unknown.with_files(vec![]);
    let empty_literal = [1, 0, 0, 0, 0, 0, 0, 0, b'q', 4, 0, 0, 0, 0, 0, 0, 0, b'r', b'u', b'f', b'f'];
    assert_eq!(run_key(&empty, folder, &|_| panic!("no files")), Some(format!("{:016x}", fnv1a_64(&empty_literal))));
}
