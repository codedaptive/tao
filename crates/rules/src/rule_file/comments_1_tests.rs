// codechi:test zit
use super::comments_1::COMMENTS_1;
use super::load_set::load_set;
use super::standard_2::STANDARD_2;

#[test]
fn comments_1_holds_only_the_ten_comment_rules_unchanged_from_standard_2() {
    let ids = [
        "tm-change-adds-comment-rust",
        "tm-change-adds-comment-swift",
        "tm-change-adds-comment-python",
        "tm-change-adds-comment-javascript",
        "tm-change-adds-comment-typescript",
        "tm-change-adds-comment-go",
        "tm-change-adds-comment-c",
        "tm-change-adds-comment-cpp",
        "tm-change-adds-doc-comment-rust",
        "tm-change-adds-doc-comment-swift",
    ];
    let (comments, _) = load_set(&COMMENTS_1).unwrap();
    let (standard, _) = load_set(&STANDARD_2).unwrap();
    assert_eq!(comments.len(), ids.len());
    for (rule, id) in comments.iter().zip(ids) {
        assert_eq!(rule.id, id);
        let original = standard.iter().find(|r| r.id == id).expect(id);
        assert_eq!(rule.engine, original.engine, "{id}");
        assert_eq!(rule.check, original.check, "{id}");
        assert_eq!(rule.kind, original.kind, "{id}");
        assert_eq!(rule.severity, original.severity, "{id}");
        assert_eq!(rule.only_with_base, original.only_with_base, "{id}");
        assert_eq!(rule.paths, original.paths, "{id}");
        assert_eq!(rule.exclude, original.exclude, "{id}");
        assert_eq!(rule.kits, original.kits, "{id}");
        assert_eq!(rule.outside_kits, original.outside_kits, "{id}");
        assert_eq!(rule.config, original.config, "{id}");
        assert_eq!(rule.params, original.params, "{id}");
        assert_eq!(rule.required_params, original.required_params, "{id}");
        assert_eq!(rule.not_applicable, original.not_applicable, "{id}");
        assert_eq!(rule.enforces, original.enforces, "{id}");
        assert_eq!(rule.leaves, original.leaves, "{id}");
        assert_eq!(rule.fix, original.fix, "{id}");
        assert_eq!(rule.embedded_text, original.embedded_text, "{id}");
        assert_eq!(rule.embedded_cases, original.embedded_cases, "{id}");
        assert_eq!(rule.failing_params, original.failing_params, "{id}");
        assert_eq!(rule.passing_params, original.passing_params, "{id}");
    }
}
