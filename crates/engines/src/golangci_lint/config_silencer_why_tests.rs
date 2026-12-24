// codechi:test zut

use super::config_silencer_why;

#[test]
fn config_silencer_why_names_the_first_key_that_leaves_out_findings() {
    let rows = [
        ("linter paths", "staticcheck", "cfg.yml", "linters:\n  exclusions:\n    paths: [vendor]\n", Some("golangci-lint config `cfg.yml` sets `linters.exclusions`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("formatter paths", "staticcheck", "cfg.yaml", "formatters:\n  exclusions: {}\n", Some("golangci-lint config `cfg.yaml` sets `formatters.exclusions`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("issue rules", "staticcheck", "cfg.yml", "issues:\n  exclude-rules: []\n", Some("golangci-lint config `cfg.yml` sets `issues.exclude-rules`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("false still counts", "staticcheck", "cfg.yml", "issues:\n  exclude-use-default: false\n", Some("golangci-lint config `cfg.yml` sets `issues.exclude-use-default`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("issue exclusion", "staticcheck", "cfg.yml", "issues:\n  exclude: [noise]\n", Some("golangci-lint config `cfg.yml` sets `issues.exclude`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("root rules", "staticcheck", "cfg.yml", "exclude-rules: []\n", Some("golangci-lint config `cfg.yml` sets `exclude-rules`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("directories", "staticcheck", "cfg.yml", "run:\n  skip-dirs: [vendor]\n", Some("golangci-lint config `cfg.yml` sets `run.skip-dirs`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("files", "staticcheck", "cfg.yml", "run:\n  skip-files: [test.go]\n", Some("golangci-lint config `cfg.yml` sets `run.skip-files`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("TOML table", "staticcheck", "cfg.toml", "[linters.exclusions]\n", Some("golangci-lint config `cfg.toml` sets `linters.exclusions`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("JSON object", "staticcheck", "cfg.json", r#"{"linters":{"exclusions":{}}}"#, Some("golangci-lint config `cfg.json` sets `linters.exclusions`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("array item", "staticcheck", "cfg.json", r#"{"groups":[{}, {"exclude-rules":[]}] }"#, Some("golangci-lint config `cfg.json` sets `groups.exclude-rules`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("mixed case", "staticcheck", "cfg.yml", "Linters:\n  Exclusions:\n", Some("golangci-lint config `cfg.yml` sets `Linters.Exclusions`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("enabled linters", "staticcheck", "cfg.yml", "version: \"2\"\nlinters:\n  enable: [govet]\n", None),
        ("issue limit", "staticcheck", "cfg.yml", "issues:\n  max-same-issues: 0\n", None),
        ("timeout", "staticcheck", "cfg.yml", "run:\n  timeout: 5m\n", None),
        ("empty", "staticcheck", "cfg.json", "", None),
        ("bad YAML", "staticcheck", "cfg.yml", "linters: [", Some("golangci-lint config `cfg.yml` does not parse as YAML, so cctao cannot tell whether it leaves out findings or files and reads no findings under it")),
        ("bad JSON", "staticcheck", "cfg.json", "{", Some("golangci-lint config `cfg.json` does not parse as JSON, so cctao cannot tell whether it leaves out findings or files and reads no findings under it")),
        ("bad TOML", "staticcheck", "cfg.toml", "[linters", Some("golangci-lint config `cfg.toml` does not parse as TOML, so cctao cannot tell whether it leaves out findings or files and reads no findings under it")),
        ("other linter", "staticcheck", "cfg.yml", "linters:\n  settings:\n    gocritic:\n      disabled-checks: [x]\n", None),
        ("second linter", "staticcheck,govet", "cfg.yml", "linters:\n  settings:\n    govet:\n      disable: [shadow]\n", Some("golangci-lint config `cfg.yml` sets `linters.settings.govet.disable`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("not a boolean", "goconst", "cfg.yml", "linters:\n  settings:\n    goconst:\n      ignore-tests: \"yes\"\n", Some("golangci-lint config `cfg.yml` sets `linters.settings.goconst.ignore-tests`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("nested rule", "revive", "cfg.yml", "linters:\n  settings:\n    revive:\n      rules:\n        - name: x\n          disabled: true\n", Some("golangci-lint config `cfg.yml` sets `linters.settings.revive.rules`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("line counting", "funlen", "cfg.yml", "linters:\n  settings:\n    funlen:\n      ignore-comments: true\n", None),
        ("threshold", "lll", "cfg.yml", "linters:\n  settings:\n    lll:\n      line-length: 120\n", None),
        ("dependency rules", "depguard", "cfg.yml", "linters:\n  settings:\n    depguard:\n      rules:\n        main:\n          files: [\"!$test\"]\n          deny:\n            - pkg: io/ioutil\n", None),
        ("allowed modules", "gomodguard", "cfg.yml", "linters:\n  settings:\n    gomodguard:\n      allowed:\n        modules: [example.com/a]\n", None),
        ("local replacements unblocked", "gomodguard", "cfg.yml", "linters:\n  settings:\n    gomodguard:\n      blocked:\n        local-replace-directives: false\n", None),
        ("local replacements unblocked, v2", "gomodguard_v2", "cfg.yml", "linters:\n  settings:\n    gomodguard_v2:\n      local-replace-directives: false\n", None),
        ("empty checks in JSON", "staticcheck", "cfg.json", r#"{"linters":{"settings":{"staticcheck":{"checks":[]}}}}"#, Some("golangci-lint config `cfg.json` sets `linters.settings.staticcheck.checks`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("null checks in JSON", "staticcheck", "cfg.json", r#"{"linters":{"settings":{"staticcheck":{"checks":null}}}}"#, None),
        ("empty string of checks in JSON", "staticcheck", "cfg.json", r#"{"linters":{"settings":{"staticcheck":{"checks":""}}}}"#, Some("golangci-lint config `cfg.json` sets `linters.settings.staticcheck.checks`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("revive without its rules", "revive", "cfg.yml", "linters:\n  settings:\n    revive: {severity: warning}\n", Some("golangci-lint config `cfg.yml` sets `linters.settings.revive.severity` without `enable-default-rules: true` or `enable-all-rules: true`, so revive runs none of its rules; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("revive without its rules in JSON", "revive", "cfg.json", r#"{"linters":{"settings":{"revive":{"max-open-files":100}}}}"#, Some("golangci-lint config `cfg.json` sets `linters.settings.revive.max-open-files` without `enable-default-rules: true` or `enable-all-rules: true`, so revive runs none of its rules; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("revive without its rules in TOML", "revive", "cfg.toml", "[linters.settings.revive]\nconfidence = 0.5\n", Some("golangci-lint config `cfg.toml` sets `linters.settings.revive.confidence` without `enable-default-rules: true` or `enable-all-rules: true`, so revive runs none of its rules; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("bidichk with one character", "bidichk", "cfg.yml", "linters:\n  settings:\n    bidichk: {right-to-left-override: true}\n", Some("golangci-lint config `cfg.yml` sets `linters.settings.bidichk.right-to-left-override` without all nine of bidichk's characters set true, so bidichk checks only the characters set true; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("bidichk with all nine characters in JSON", "bidichk", "cfg.json", r#"{"linters":{"settings":{"bidichk":{"left-to-right-embedding":true,"right-to-left-embedding":true,"pop-directional-formatting":true,"left-to-right-override":true,"right-to-left-override":true,"left-to-right-isolate":true,"right-to-left-isolate":true,"first-strong-isolate":true,"pop-directional-isolate":true}}}}"#, None),
        ("bidichk with one character off", "bidichk", "cfg.yml", "linters:\n  settings:\n    bidichk: {right-to-left-override: false}\n", None),
        ("null at a boolean", "errorlint", "cfg.yml", "linters:\n  settings:\n    errorlint:\n      errorf: null\n", None),
        ("empty text at a boolean", "errorlint", "cfg.yml", "linters:\n  settings:\n    errorlint:\n      errorf: \"\"\n", Some("golangci-lint config `cfg.yml` sets `linters.settings.errorlint.errorf`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("null at a threshold", "cyclop", "cfg.yml", "linters:\n  settings:\n    cyclop:\n      max-complexity: ~\n", None),
        ("revive with its default rules", "revive", "cfg.yml", "linters:\n  settings:\n    revive: {severity: warning, enable-default-rules: true}\n", None),
        ("allowed replacements", "gomoddirectives", "cfg.yml", "linters:\n  settings:\n    gomoddirectives:\n      replace-allow-list: [example.com/a]\n", None),
        ("allow multiple wraps", "errorlint", "cfg.yml", "linters:\n  settings:\n    errorlint:\n      errorf-multi: true\n", None),
        ("keep default exclusions", "errcheck", "cfg.yml", "linters:\n  settings:\n    errcheck:\n      disable-default-exclusions: false\n", None),
        ("only two returns", "nilnil", "cfg.yml", "linters:\n  settings:\n    nilnil:\n      only-two: true\n", None),
        ("recvcheck built-in exclusions", "recvcheck", "cfg.yml", "linters:\n  settings:\n    recvcheck:\n      disable-builtin: false\n", None),
        ("recvcheck without built-in exclusions", "recvcheck", "cfg.yml", "linters:\n  settings:\n    recvcheck:\n      disable-builtin: true\n", None),
        ("goconst match-constant default", "goconst", "cfg.yml", "linters:\n  settings:\n    goconst:\n      match-constant: true\n", None),
        ("goconst match-constant off", "goconst", "cfg.yml", "linters:\n  settings:\n    goconst:\n      match-constant: false\n", None),
        ("protogetter append default", "protogetter", "cfg.yml", "linters:\n  settings:\n    protogetter:\n      replace-first-arg-in-append: false\n", None),
        ("protogetter append first argument", "protogetter", "cfg.yml", "linters:\n  settings:\n    protogetter:\n      replace-first-arg-in-append: true\n", None),
        ("protogetter generated default", "protogetter", "cfg.yml", "linters:\n  settings:\n    protogetter:\n      skip-any-generated: false\n", None),
        ("protogetter skip generated", "protogetter", "cfg.yml", "linters:\n  settings:\n    protogetter:\n      skip-any-generated: true\n", None),
        ("exhaustruct_v5 enforce-patterns default", "exhaustruct_v5", "cfg.yml", "linters:\n  settings:\n    exhaustruct_v5:\n      enforce-patterns: []\n", None),
        ("testifylint enable adds", "testifylint", "cfg.yml", "linters:\n  settings:\n    testifylint:\n      enable: [len]\n", None),
        ("mixed case setting", "staticcheck", "cfg.yml", "Linters:\n  Settings:\n    StaticCheck:\n      Checks: [SA1000]\n", Some("golangci-lint config `cfg.yml` sets `Linters.Settings.StaticCheck.Checks`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("JSON setting", "errorlint", "cfg.json", r#"{"linters":{"settings":{"errorlint":{"asserts":false}}}}"#, Some("golangci-lint config `cfg.json` sets `linters.settings.errorlint.asserts`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it")),
        ("TOML setting", "goconst", "cfg.toml", "[linters.settings.goconst]\nignore-tests = true\n", Some("golangci-lint config `cfg.toml` sets `linters.settings.goconst.ignore-tests`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it")),
    ];
    let failed: Vec<String> = rows
        .into_iter()
        .filter_map(|(case, check, name, text, want)| {
            let got = config_silencer_why(name, text, check);
            (got.as_deref() != want).then(|| format!("{case}: got {got:?}, wanted {want:?}"))
        })
        .collect();
    assert!(failed.is_empty(), "failed rows: {failed:#?}");
}
