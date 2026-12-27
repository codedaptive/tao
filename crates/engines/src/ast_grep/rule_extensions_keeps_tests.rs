// codechi:test zut
use super::RuleExtensions;
use std::path::Path;

#[test]
fn rule_extensions_keeps_cases() {
    for language in [
        "bash", "c", "c++", "cs", "css", "ex", "hs", "hcl", "html", "java", "json", "kt", "lua", "nix",
        "php", "rb", "scala", "sol", "swift", "yml", "go", "python", "typescript", "tsx", "rs",
    ] {
        assert!(!RuleExtensions::of(&format!("language: {language}")).keeps(Path::new("a.txt")), "{language}");
    }
    let pair = "language: rust\n---\nlanguage: python";
    let leading = "---\nlanguage: rust\n--- # second rule\nlanguage: python";
    for (label, yaml, path, expected) in [
        ("rust source", "language: rust", "a.rs", true),
        ("case sensitive extension", "language: rust", "a.RS", false),
        ("no extension", "language: rust", "README", false),
        ("list language", "language: [rust]", "README", true),
        ("comments only", " # comment\n---\n# end", "README", true),
        ("comment after language", "language: rust\n---\n# note", "README.md", false),
        ("blank after language", "language: rust\n---\n\n", "README.md", false),
        ("not a marker", "language: rust\n---extra: value", "README", false),
        ("bash script", "language: bash", "a.sh", true),
        ("C header", "language: c", "a.h", true),
        ("C++ header", "language: c++", "a.hpp", true),
        ("C sharp", "language: cs", "a.cs", true),
        ("stylesheet", "language: css", "a.scss", true),
        ("elixir", "language: ex", "a.exs", true),
        ("haskell", "language: hs", "a.hs", true),
        ("hcl", "language: hcl", "a.hcl", true),
        ("html", "language: html", "a.xhtml", true),
        ("java", "language: java", "a.java", true),
        ("json", "language: json", "a.json", true),
        ("kotlin", "language: kt", "a.kts", true),
        ("lua", "language: lua", "a.lua", true),
        ("nix", "language: nix", "a.nix", true),
        ("php", "language: php", "a.php", true),
        ("ruby", "language: rb", "a.gemspec", true),
        ("scala", "language: scala", "a.sbt", true),
        ("solidity", "language: sol", "a.sol", true),
        ("swift", "language: swift", "a.swift", true),
        ("yaml", "language: yml", "a.yaml", true),
        ("rust readme", "language: rust", "README.md", false),
        ("mixed case", "language: \"Rust\"", "a.rs", true),
        ("rust alias", "language: rs", "a.rs", true),
        ("javascript source", "language: javascript", "a.js", true),
        ("javascript module", "language: javascript", "a.mjs", true),
        ("javascript commonjs", "language: javascript", "a.cjs", true),
        ("javascript jsx", "language: javascript", "a.jsx", true),
        ("javascript excludes ts", "language: javascript", "a.ts", false),
        ("javascript readme", "language: javascript", "README.md", false),
        ("typescript module", "language: typescript", "a.mts", true),
        ("typescript excludes tsx", "language: typescript", "a.tsx", false),
        ("tsx source", "language: tsx", "a.tsx", true),
        ("python stub", "language: python", "b.pyi", true),
        ("go alias", "language: golang", "main.go", true),
        ("unknown with rust source", "language: mylang", "a.rs", true),
        ("unknown with readme", "language: mylang", "README.md", true),
        ("two languages rust", pair, "a.rs", true),
        ("two languages python", pair, "b.py", true),
        ("two languages readme", pair, "README.md", false),
        ("leading marker rust", leading, "a.rs", true),
        ("leading marker python", leading, "b.py", true),
        ("leading marker readme", leading, "README.md", false),
        ("second unknown", "language: rust\n---\nlanguage: mylang", "README.md", true),
        ("second missing language", "language: rust\n---\nid: example", "README.md", true),
        ("second unreadable", "language: rust\n---\nlanguage: python\nrule: [", "README.md", true),
        ("no documents", "---\n---", "README.md", true),
        ("missing language", "id: example", "README.md", true),
        ("invalid yaml", "language: rust\nrule: [", "README.md", true),
        ("nested language", "rule:\n  language: rust", "README.md", true),
    ] {
        assert_eq!(RuleExtensions::of(yaml).keeps(Path::new(path)), expected, "{label}");
    }
}
