# GitRepo conditions

## GitRepo::default
- Provides a Lifecycle git adapter for the repository selected by the caller. (`git_repo_default_uses_the_lifecycle_policy`)
- ccvcslib v1.3.1 runs its stored-object reads with `GIT_NO_REPLACE_OBJECTS=1` and `GIT_GRAFT_FILE=/dev/null`, so a replace ref or a graft does not change what `resolve_revision`, `commits_between`, `commit_details`, `file_bytes_at_revision`, `read_no_follow_at_revision` and `added_lines` answer. (`git_repo_contract`, the replace and graft rows)

## GitRepo::init
- It runs ccvcslib v1.3.1's `Vcs::make_repository`: an existing repository keeps its top and HEAD, a plain folder becomes a repository top, and a subfolder of a repository becomes a nested top. (`git_repo_contract`)
- Errors go through repo_error: a missing folder or a file becomes NotAWorkingCopy, decided by ccvcslib before git starts (`git_repo_contract`); a git failure becomes Failed (`git_repo_contract`, the unknown commit rows); ccvcslib's Unavailable, which it gives when no git is found, becomes Unavailable (`maps_repo_error`).
- `init` forgets every working-copy top the `GitRepo` kept, whether it succeeds or fails. (`forget_tops_makes_the_next_call_find_the_top_again`, `init_forgets_the_kept_tops`)

## GitRepo::top
- Returns git's working-copy root unchanged for the source and the copy. (`git_repo_contract`)
- Outside a repository returns NotAWorkingCopy. (`git_repo_contract`)
- A folder that does not exist returns NotAWorkingCopy. (`repo_contract`, both makers)
- A repository whose .git/HEAD holds garbage gives NotAWorkingCopy. (`git_repo_broken_head_is_not_a_working_copy`)

## GitRepo::resolve_revision
- A branch and HEAD resolve to their commit IDs. (`git_repo_contract`)
- An unknown branch gives None. (`git_repo_contract`)
- A folder outside every repository gives NotAWorkingCopy. (`git_repo_contract`, the outside rows)

## GitRepo::commits_between
- Returns the commits reachable from the tip but not the base. (`git_repo_contract`)
- Equal endpoints give no commits. (`git_repo_contract`)
- An unknown commit gives Failed. (`git_repo_contract`, the unknown commit rows)

## GitRepo::commit_details
- A root has no parents. (`git_repo_contract`)
- An unknown commit gives Failed. (`git_repo_contract`, the unknown commit rows)

## GitRepo::commit_signature
- An unsigned commit has no signer or key. (`git_repo_contract`)
- An unknown commit gives Failed. (`git_repo_contract`, the unknown commit rows)

## GitRepo::file_bytes_at_revision
- An unknown full id gives None. (`git_repo_contract`, through `repo_contract_read_no_follow::check_read_no_follow`)
- Returns the requested revision's bytes. (`git_repo_contract`)
- With a textconv driver set in the repository, this and read_no_follow_at_revision give the stored bytes. (`git_repo_reads_stored_bytes_under_textconv`)
- A missing path gives None. (`git_repo_contract`)

## GitRepo::read_no_follow_at_revision
- An error from `file_bytes_at_revision(dir, revision, ".")` is the answer. (`git_repo_contract`, the unknown revision rows and the unknown short id row)
- An id that is not a full id is resolved with `resolve_revision` first: a short id of a commit reads that commit's entry. (`git_repo_contract`, the short id row)
- A short id that git shows but that names no commit, such as a tree's, gives None; an unknown short id gives `file_bytes_at_revision(dir, id, ".")`'s error before it is resolved. (`git_repo_contract`, the short tree id row and the unknown short id row)
- The entry comes from ccvcslib's `tree_entry`, read from the top of the working copy, so a subfolder `dir` and a path starting with `-` are read as given. (`git_repo_contract`)
- A file or an executable file gives its bytes from `stored_contents` with the entry's id; any other kind, or nothing there, gives None. (`read_no_follow_at_revision_reads_only_file_blobs`, `git_repo_contract`)
- An empty or `/`-ending path gives None. (`git_repo_contract`, the empty path, /-ending path and /-ending file rows)
- When `tree_entry` fails, the answer is `file_bytes_at_revision(dir, revision, path)`'s error, or None when it gives none; a path holding a NUL byte is the real-git row. (`read_no_follow_at_revision_reads_only_file_blobs`, `git_repo_contract`)
- The real-git rows build the kinds commit with plumbing on branch `kinds`, with no link on disk, so they run on every OS. (`git_repo_contract`)
- For one `GitRepo`, the `file_bytes_at_revision(dir, revision, ".")` probe runs once per working-copy top and full revision id. Only an Ok is kept, so after an error the next call probes again. A short id probes on every call. (`probe_once_runs_the_probe_once_per_top_and_full_id`, `read_no_follow_at_revision_probes_once_per_top_and_full_id`)
- Each `GitRepo` finds a directory's top once and keeps it only when found. `init` through the same `GitRepo` forgets every kept top, so a read through a subfolder after a nested init answers from the nested top. (`forget_tops_makes_the_next_call_find_the_top_again`, `init_forgets_the_kept_tops`)

## GitRepo::changes
- Both comparisons return changed paths and an available patch. (`git_repo_contract`)

## GitRepo::added_lines
- A path selection limits the answer. (`git_repo_contract`)
- An empty selection includes all additions. (`git_repo_contract`, the all-additions row: a.txt and keep.txt)

## GitRepo::tracked_entries
- Lists tracked paths for the selected copy. (`git_repo_contract`)
- A folder outside every repository gives NotAWorkingCopy. (`git_repo_contract`, the outside rows)

## GitRepo::untracked_entries
- Returns untracked paths excluding ignored files. (`git_repo_contract`)
- A folder outside every repository gives NotAWorkingCopy. (`git_repo_contract`, the outside rows)

## GitRepo::ignored_folders
- Returns ignored folders with trailing slash. (`git_repo_contract`)
- A folder outside every repository gives NotAWorkingCopy. (`git_repo_contract`, the outside rows)

## GitRepo::nested_repository_pins
- No nested repositories gives an empty list. (`git_repo_contract`)
- A gitlink in the working copy's index gives its path and pinned commit. (`git_repo_contract`, the gitlink row)
- A folder outside every repository gives NotAWorkingCopy. (`git_repo_contract`, the outside rows)

## GitRepo::make_working_copy_at
- Creates a working copy at the requested commit. (`git_repo_contract`)
- An existing destination yields Failed. (`git_repo_contract`)
- An unknown commit gives Failed. (`git_repo_contract`, the unknown commit rows)

## repo_error
- NotAWorkingCopy stays NotAWorkingCopy. (`maps_repo_error`)
- Cancellation gives Stopped with ccvcslib’s message `stopped: cancelled`. (`maps_repo_error`)
- An expired deadline with `lock` left gives Stopped with ccvcslib’s message `stopped: deadline passed; lock files left: lock`. (`maps_repo_error`)
- Unavailable when no git is found or the time limit stops git; a git that will not start, or whose output cannot be read, is Failed with no exit status. (`maps_repo_error`)
- A failure keeps its exit status, and its message is its Display: the message, then `; git <args> was stopped by signal N` when a signal ended git. (`maps_repo_error`)
- A failure without a status keeps its Display as its message and has no status. (`maps_repo_error`)

## oid
- Empty revision text gives an empty ID. (`maps_oid`)
- Non-ID text passes through without validation. (`maps_oid`)
- Mixed case is preserved. (`maps_oid`)

## revision
- An empty ID gives empty revision text. (`maps_revision`)
- Non-ID text passes through without validation. (`maps_revision`)
- Mixed case is preserved. (`maps_revision`)

## commit_details
- Preserves the tree ID. (`maps_commit_details`)
- A root keeps its empty parent list. (`maps_commit_details`)
- A merge keeps both parents in order. (`maps_commit_details`)
- Author and committer remain distinct. (`maps_commit_details`)
- The message keeps its trailing newline. (`maps_commit_details`)

## person
- Keeps the name, email and date with its positive offset. (`maps_person`)
- An empty email stays empty. (`maps_person`)
- A negative date offset keeps its sign. (`maps_person`)

## commit_signature
- An unsigned commit keeps no signer or key. (`maps_commit_signature`)
- A good signature keeps its signer and key. (`maps_commit_signature`)

## signature_verdict
- Good stays Good. (`maps_signature_verdict`)
- Bad stays Bad. (`maps_signature_verdict`)
- GoodUnknownValidity stays GoodUnknownValidity. (`maps_signature_verdict`)
- GoodExpiredSignature stays GoodExpiredSignature. (`maps_signature_verdict`)
- GoodExpiredKey stays GoodExpiredKey. (`maps_signature_verdict`)
- GoodRevokedKey stays GoodRevokedKey. (`maps_signature_verdict`)
- Unsigned stays Unsigned. (`maps_signature_verdict`)
- CannotCheck preserves the reason. (`maps_signature_verdict`)

## changes_since
- An explicit revision passes through as the comparison base. (`maps_changes_since`)
- LastRevision selects the last commit comparison. (`maps_changes_since`)

## changes
- Empty paths and an absent patch remain empty and absent. (`maps_changes`)
- An added path and its patch are preserved. (`maps_changes`)

## changed_path
- A deletion keeps its path. (`maps_changed_path`)
- A rename keeps both the destination and source paths. (`maps_changed_path`)

## change_kind
- Added stays Added. (`maps_change_kind`)
- Changed stays Changed. (`maps_change_kind`)
- Deleted stays Deleted. (`maps_change_kind`)
- Renamed retains its source path. (`maps_change_kind`)

## added_lines
- A path with no ranges stays in the result. (`maps_added_lines`)
- Multiple ranges stay with their path in order. (`maps_added_lines`)

## line_range
- A single line starting at 1 keeps bounds 1 and 2. (`maps_line_range`)
- A longer range keeps both half-open bounds. (`maps_line_range`)

## tracked_entry
- A missing link keeps its path, kind and state. (`maps_tracked_entry`)
- A left-out file keeps its path, kind and state. (`maps_tracked_entry`)

## revision_entry_kind
- File stays File. (`maps_revision_entry_kind`)
- ExecutableFile stays ExecutableFile. (`maps_revision_entry_kind`)
- Link stays Link. (`maps_revision_entry_kind`)
- NestedRepository stays NestedRepository. (`maps_revision_entry_kind`)
- A folder in a tracked listing fails without an exit status. (`maps_revision_entry_kind`)

## work_tree_state
- CheckedOut stays CheckedOut. (`maps_work_tree_state`)
- LeftOut stays LeftOut. (`maps_work_tree_state`)
- Missing stays Missing. (`maps_work_tree_state`)

## nested_pin
- A top-level pin retains its path and revision. (`maps_nested_pin`)
- A deeper pin retains the full path and revision. (`maps_nested_pin`)
