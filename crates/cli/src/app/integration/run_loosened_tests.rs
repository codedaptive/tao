// codechi:test zit
use super::super::BaselineWorld;
use super::home::Home;
use std::fs;

#[test]
fn loosened_needs_a_rule_file_before_it_reads_the_base() {
    let repo = Home((BaselineWorld::real().make_folder)().unwrap());
    let world = super::super::RulesWorld::real();
    let path = repo.0.join("tao.toml");
    assert_eq!((world.now_bytes)(&path), None);
    let args = crate::RulesArgs { base: Some("HEAD".into()), loosened: true, ..Default::default() };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(crate::run_rules(&args, &repo.0, &world, &mut out, &mut err), 2);
    assert!(out.is_empty());
    assert!(String::from_utf8(err).unwrap().contains("tao.toml"));
    fs::write(&path, [255]).unwrap();
    assert_eq!((world.now_bytes)(&path), Some(vec![255]));
}
