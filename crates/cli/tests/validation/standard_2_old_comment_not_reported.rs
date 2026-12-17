// codechi:test zit
use crate::absent_engine_reason::absent_engine_reason;
use crate::cctao::cctao;
use crate::check::Check;
use crate::repo::Repo;

const RULE: &str = "tm-change-adds-comment-rust";

const BASE: &str = "pub fn read(units: u32) -> u32 {
    // the reading is in whole units
    units
}
";

const CHANGED: &str = "pub fn read(units: u32) -> u32 {
    // the reading is in whole units
    units
}

pub fn half(units: u32) -> u32 {
    // the reading is rounded down
    units / 2
}
";

#[test]
fn an_old_comment_in_a_touched_file_is_not_reported() {
    let mut check = Check::new(
        "an_old_comment_in_a_touched_file_is_not_reported",
        "standard@2; src/meter.rs committed with a plain comment at line 2, then changed to add a function \
         holding a new plain comment at line 7",
    );
    let repo = Repo::new();
    repo.write("tao.toml", "version = 1\nbaseline = [\"standard@2\"]\n");
    repo.write("src/meter.rs", BASE);
    let base = repo.commit("base: one old comment");
    repo.write("src/meter.rs", CHANGED);
    repo.commit("adds a function and a new comment");

    let args = ["check", "--json", "--base", base.as_str()];
    let a = cctao(&repo, &args);
    check.saw_cctao(&args, a.code, &a.json);
    if let Some(why) = absent_engine_reason(&a, &["ast-grep"], RULE) {
        check.not_run(why);
        return;
    }
    let f: Vec<_> = a.findings().iter().filter(|f| f["rule"] == RULE).collect();
    assert_eq!(f.len(), 1, "the new comment alone: {:#}\n{}", a.json, a.stderr);
    assert_eq!(f[0]["path"], "src/meter.rs");
    assert_eq!(f[0]["line"], 7);
    assert_eq!(f[0]["severity"], "error");
}
