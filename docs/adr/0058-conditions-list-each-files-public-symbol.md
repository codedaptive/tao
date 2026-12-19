# 0058. CONDITIONS.md lists each file's public symbol

- Date: 2026-12-17
- Decided by: the designer while Bob was away. It takes engines' pick (#8613) for wave 3.
- Spec change: SPEC-layers, "Conditions". A public function, for CONDITIONS.md, is every function or method visible
  outside its own file (`pub`, `pub(crate)` or `pub(super)`): under the small-files charter, each file's one public
  symbol. A private helper inside a file is covered by the conditions of its file's function.

## Why
- Bob's brief says "each public function gets one line per condition it must meet", and "a test with no condition is
  deleted". In Rust, "public" could mean `pub` alone, which is the crate's interface. The rules, procio and host
  lists were written that way, and engines asked which reading holds.
- A sibling unit test proves one level: its file's symbol (house rule 5). With `pub` alone, engines' internal/ and
  ast_grep/ would list 9 functions for 142 files. The sibling tests of the other 133 would check no listed condition
  and be deleted, or their conditions would be tested through the 9 entry points. Those tests would be deep, against
  house rule 8 and the brief's 3-link target.
- Ting's lists are `pub` alone because Ting split into micro-crates, so a Ting crate's `pub` surface is about the
  size of one Tao file. Tao does not split its crates (the wave plan; a split of engines waits on the 30-minute
  figure), so the file is the unit here.
- With this reading, the total of conditions counts the same thing in every crate: the tests each file's function
  needs.
