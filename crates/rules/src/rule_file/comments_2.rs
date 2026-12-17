use super::baseline_set::BaselineSet;

macro_rules! carried {
    ($($path:literal),* $(,)?) => {
        &[$(($path, include_str!(concat!("../../baseline/comments/2/", $path)))),*]
    };
}

pub(crate) const COMMENTS_2: BaselineSet = BaselineSet {
    name: "comments",
    version: 2,
    ready: true,
    text: include_str!("../../baseline/comments/2/set.toml"),
    yaml: carried![
        "ast-grep/tm-change-adds-comment-rust.yml",
        "ast-grep/tm-change-adds-comment-swift.yml",
        "ast-grep/tm-change-adds-comment-python.yml",
        "ast-grep/tm-change-adds-comment-javascript.yml",
        "ast-grep/tm-change-adds-comment-typescript.yml",
        "ast-grep/tm-change-adds-comment-go.yml",
        "ast-grep/tm-change-adds-comment-c.yml",
        "ast-grep/tm-change-adds-comment-cpp.yml",
        "ast-grep/tm-change-adds-doc-comment-rust.yml",
        "ast-grep/tm-change-adds-doc-comment-swift.yml",
    ],
    cases: carried![
        "cases/tm-change-adds-comment-rust/failing/worker.rs",
        "cases/tm-change-adds-comment-rust/passing/worker.rs",
        "cases/tm-change-adds-comment-rust/passing/vendor/lib.rs",
        "cases/tm-change-adds-comment-rust/passing/level.rs",
        "cases/tm-change-adds-comment-swift/failing/Worker.swift",
        "cases/tm-change-adds-comment-swift/passing/Worker.swift",
        "cases/tm-change-adds-comment-swift/passing/vendor/Lib.swift",
        "cases/tm-change-adds-comment-swift/passing/Level.swift",
        "cases/tm-change-adds-comment-python/failing/worker.py",
        "cases/tm-change-adds-comment-python/passing/worker.py",
        "cases/tm-change-adds-comment-python/passing/vendor/lib.py",
        "cases/tm-change-adds-comment-python/passing/level.py",
        "cases/tm-change-adds-comment-javascript/failing/worker.js",
        "cases/tm-change-adds-comment-javascript/passing/worker.js",
        "cases/tm-change-adds-comment-javascript/passing/vendor/lib.js",
        "cases/tm-change-adds-comment-javascript/passing/level.js",
        "cases/tm-change-adds-comment-typescript/failing/worker.ts",
        "cases/tm-change-adds-comment-typescript/passing/worker.ts",
        "cases/tm-change-adds-comment-typescript/passing/vendor/lib.ts",
        "cases/tm-change-adds-comment-typescript/passing/level.ts",
        "cases/tm-change-adds-comment-go/failing/worker.go",
        "cases/tm-change-adds-comment-go/passing/worker.go",
        "cases/tm-change-adds-comment-go/passing/vendor/lib.go",
        "cases/tm-change-adds-comment-go/passing/level.go",
        "cases/tm-change-adds-comment-c/failing/worker.c",
        "cases/tm-change-adds-comment-c/passing/worker.c",
        "cases/tm-change-adds-comment-c/passing/vendor/lib.c",
        "cases/tm-change-adds-comment-c/passing/level.c",
        "cases/tm-change-adds-comment-cpp/failing/worker.cpp",
        "cases/tm-change-adds-comment-cpp/passing/worker.cpp",
        "cases/tm-change-adds-comment-cpp/passing/vendor/lib.cpp",
        "cases/tm-change-adds-comment-cpp/passing/level.cpp",
        "cases/tm-change-adds-doc-comment-rust/failing/api.rs",
        "cases/tm-change-adds-doc-comment-rust/passing/api.rs",
        "cases/tm-change-adds-doc-comment-swift/failing/Api.swift",
        "cases/tm-change-adds-doc-comment-swift/passing/Api.swift",
    ],
};
