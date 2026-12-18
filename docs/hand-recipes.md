# Hand recipes

These steps are for one case only: a fault in a code-chi tool blocks the fix for that same fault, and the step that
would prove or ship the fix is the blocked one. Do only the blocked step by hand. Label the evidence "by hand": the
failure reproduced, the fix working, and the fix's tests run fresh, with no stored answers counted. Afterwards, write
one moot note (`codeteam/records`) with the commands, the evidence, what was put back, and the commit to go back to.
Once the fix is installed, rerun the skipped step through its tool.

## Build and install cctao from one commit, without gates

1. Record the build you are replacing. On each machine that has cctao installed, run `cctao --version` and note the
   output, for example `cctao 1.1.1 (940f602f2709)`. Then keep a copy:
   `cp ~/.local/bin/cctao ~/.local/bin/cctao.prev`.
2. Make a clean checkout of the commit in your scratch folder:
   `git -C ~/devlop/tao worktree add --detach "$TMPDIR/cctao-<sha>" <sha>`.
3. Build it clean, with the lockfile as committed, into a fresh target folder:
   `cd "$TMPDIR/cctao-<sha>" && CARGO_TARGET_DIR="$TMPDIR/cctao-<sha>-target" cargo build --release --locked -p cli --bin cctao`.
4. Check the binary before you install it:
   `"$TMPDIR/cctao-<sha>-target/release/cctao" --version` must print the commit's first 12 characters. `unknown`
   means it was not built from a git checkout, so start again at step 2.
5. Install it on the Mac: `install -m 755 "$TMPDIR/cctao-<sha>-target/release/cctao" ~/.local/bin/cctao`. Then
   run `cctao --version` and check that it names the same commit.
6. Install it on omega and alphaLLM. If `uname -sm` there matches the Mac's, copy the binary and repeat step 5
   there. Otherwise, repeat steps 1 to 5 on that machine from the same commit, after
   `git -C ~/devlop/tao fetch origin <sha>`.
7. Tell the other Orcs that the shared cctao changed, and to which commit.
8. Clean up: `git -C ~/devlop/tao worktree remove "$TMPDIR/cctao-<sha>"`. Leave the target folder in `$TMPDIR`
   for the sweep.

**The way back.** On each machine, run `install -m 755 ~/.local/bin/cctao.prev ~/.local/bin/cctao`. Then run
`cctao --version` and check that it prints the version noted in step 1. If the saved copy is gone, install the
last release with `CCTAO_VERSION=<tag>` and `install.sh`. That puts the binary in `~/.cctao/bin` with a link at
`~/.local/bin/cctao`, so move the plain file at that path aside first.

## Run tao's tests without Jin

Do this only when Jin is the blocked tool.

1. In the clean checkout from step 2 above, run `cargo test --workspace --locked 2>&1 | tee "$TMPDIR/by-hand-tests-<sha>.txt"`.
2. Keep the whole output file as hand evidence. If a test fails, the fix is not proven; don't install it.

**The way back.** Nothing to undo: this changes no state. Once Jin runs again, prove the same commit through it.
