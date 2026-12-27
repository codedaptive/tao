const RULES: &str = r#"version = 1
baseline = ["house@2"]

[[rule]]
id = "no-unwrap"
engine = "ast-grep"
check = "rules/no-unwrap.yml"
paths = ["**/*.rs"]
severity = "error"
fix = "Handle the error or missing value explicitly."

[[rule]]
id = "no-none-compare"
engine = "ruff"
check = "E711"
severity = "error"
fix = "Compare with `is None`."

[[rule]]
id = "no-force-cast"
engine = "swiftlint"
check = "force_cast"
severity = "error"
fix = "Use `as?` and handle nil."
"#;

const OFF: [&str; 38] = [
    "tm-house-no-unwrap-rust",
    "tm-house-no-expect-rust",
    "tm-house-no-unsafe-rust",
    "tm-house-no-print-stdout-rust",
    "tm-house-no-todo-python",
    "tm-house-no-todo-swift",
    "tm-house-no-todo-rust",
    "tm-house-no-force-cast-swift",
    "tm-house-no-force-try-swift",
    "tm-house-no-force-unwrapping-swift",
    "tm-house-no-as-conversions-rust",
    "tm-house-no-assign-then-return-python",
    "tm-house-no-let-and-return-rust",
    "tm-house-arg-type-hints-python",
    "tm-house-return-type-hints-python",
    "tm-house-pathlib-python",
    "tm-house-one-public-symbol-rust",
    "tm-house-one-declaration-swift",
    "tm-house-file-name-swift",
    "tm-house-file-length-swift",
    "tm-house-no-stored-bool-swift",
    "tm-house-no-stored-bool-rust",
    "tm-house-bitmap-int64-swift",
    "tm-house-bitmap-int64-rust",
    "tm-house-leading-trailing-swift",
    "tm-house-display-text-literal-swift",
    "tm-house-swift-testing-swift",
    "tm-house-test-asserts-sentence-rust",
    "tm-house-test-asserts-sentence-python",
    "tm-house-test-asserts-sentence-swift",
    "tm-house-unit-test-fakes-own-kit-rust",
    "tm-house-unit-test-fakes-own-kit-python",
    "tm-house-test-setup-heavier-rust",
    "tm-house-test-setup-heavier-python",
    "tm-house-test-setup-heavier-swift",
    "tm-house-no-register-citation-rust",
    "tm-house-no-register-citation-swift",
    "tm-house-no-register-citation-python",
];

pub fn fixture_rules() -> String {
    OFF.iter().fold(String::from(RULES), |text, id| {
        text + &format!("\n[[override]]\nrule = \"{id}\"\noff = true\n")
    })
}
