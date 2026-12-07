#!/bin/sh
# accept.sh REPORT: `make accept` (mission, Done; S-31, SPEC-accept). Runs the validation target
# crates/cli/tests/validation through test_one.sh, as before, so the tests print on the terminal as they did; one line
# naming the report follows. Each acceptance case writes its part into a temporary folder this script names in
# ACCEPT_PARTS (crates/cli/tests/validation: check_new.rs names the part, check_drop.rs writes it). Then it writes
# the markdown report to REPORT: a head (commit, date, the test run's exit code, then the cctao version and each
# engine's version with its tested line or untested), one section per check, the tested lines and what this run
# proved, and a last line of totals.
# Every case that crates/cli/tests/validation/checks.txt
# lists is in the report, in its order: with its part (PASS, FAIL, NOT RUN (<why>), or OFF <platform> (<why>) for a
# case kept off this platform), FAIL named missing when it wrote none (a filtered run, a test target that did not
# build, a part that could not be written; SPEC-accept: every case writes exactly one part), or NOT RUN when its part
# was cut short before a whole Result line.
# The whole suite on Windows and Linux is not run here; make windows-run and make linux-run stay as checks made
# alone. The script exits with the test run's exit code when it failed; else 1 when a check failed (a missing
# part included); else 3 when any check is NOT RUN, said on stderr, since a check not run has not passed (S-34); else
# 0. OFF changes no exit. When the report cannot be
# written it exits non-zero with the reason on stderr.
# The commit is HEAD when the current folder is the top of a git checkout, noted when a file there differs from it,
# a deleted one included. In a jj folder jj answers, comparing only the files the folder holds, so a file a sparse
# request folder never held is not a change; elsewhere git diff does. ACCEPT_COMMIT, when set, names it instead.
set -u
report=$1
here=$(dirname "$0")
list=crates/cli/tests/validation/checks.txt
parts=$(mktemp -d "${TMPDIR:-/tmp}/cctao-accept-parts.XXXXXX") || exit 1
trap 'rm -r "$parts"' EXIT

ACCEPT_PARTS=$parts sh "$here/test_one.sh" crates/cli/tests/validation validation
rc=$?

# Says on stderr that the report was not written, and why; exits non-zero (the test run's code when it failed).
not_written() {
    echo "accept: the report was not written to $report: $1" >&2
    [ "$rc" -ne 0 ] || rc=1
    exit "$rc"
}

commit=${ACCEPT_COMMIT:-}
if [ -z "$commit" ]; then
    if [ "$(git rev-parse --show-toplevel 2>/dev/null)" = "$(pwd -P)" ]; then
        commit=$(git rev-parse HEAD)
        if [ -d .jj ] && command -v jj >/dev/null 2>&1; then
            changes=$(jj diff --summary -r @) || changes="jj diff failed"
        else
            git diff --quiet HEAD && changes= || changes="git diff found changes"
        fi
        [ -z "$changes" ] || commit="$commit, with uncommitted changes"
    else
        commit="not known: not run at the top of a git checkout, and ACCEPT_COMMIT is not set"
    fi
fi

# The sections: every case checks.txt lists (order|case|section), each with its part or a FAIL entry naming it missing.
no_result="missing: the case wrote no part (a filtered run, a test target that did not build, or a part that could"
no_result="$no_result not be written; the terminal says which)"
cut_short="its part was cut short before a whole Result line (a write that failed part way); the terminal says why"
sections() {
    previous=
    while IFS='|' read -r order name title; do
        case "$order" in "" | "#"*) continue ;; esac
        if [ "$title" != "$previous" ]; then
            printf '\n## %s\n' "$title"
            previous=$title
        fi
        echo
        if [ -f "$parts/$order-$name.md" ]; then
            cat "$parts/$order-$name.md"
            last=$(grep -E '^Result: (PASS|FAIL|NOT RUN \(.*\)|OFF (macos|linux|windows) \(.*\))$' "$parts/$order-$name.md" |
                tail -n 1)
            if [ -z "$last" ]; then
                printf '\nResult: NOT RUN (%s)\n' "$cut_short"
                last="Result: NOT RUN"
            fi
        else
            printf '### %s\n\nResult: FAIL (%s)\n' "$name" "$no_result"
            last="Result: FAIL"
        fi
        printf '%s\n' "$last" >> "$parts/results.txt"
    done < "$list"
}

: > "$parts/results.txt" || not_written "could not start the tally"
sections > "$parts/sections.md" || not_written "could not assemble the sections from $list"

# The number of cases whose result is `<$1>`: one result per case, its last whole Result line, so a part cut short
# inside its own NOT RUN line is counted once.
count() {
    grep -c "^Result: $1" "$parts/results.txt"
}

failed=$(count FAIL)
not_run=$(count 'NOT RUN')

# cli records engine|tested lines|version or none|matching line or untested in 00-lines.txt.
# Only a green run proves a matching line; OFF cases do not change the run's verdict.
tested_lines() {
    printf '\n## Tested lines\n\n'
    if [ ! -f "$parts/00-lines.txt" ]; then
        printf 'Tested lines: not recorded\n'
        return
    fi
    while IFS='|' read -r engine lines version line || [ -n "$engine" ]; do
        [ -n "$engine" ] || continue
        if [ "$version" = none ]; then
            proof='not proved (not available)'
        elif [ -z "$line" ] || [ "$line" = untested ]; then
            proof='not proved (untested)'
        elif [ "$rc" -ne 0 ] || [ "$failed" -ne 0 ] || [ "$not_run" -ne 0 ]; then
            proof='not proved (the run did not pass)'
        else
            proof="proved by this run (line $line)"
        fi
        printf -- '- %s: lines %s; version %s; %s\n' "$engine" "$lines" "$version" "$proof"
    done < "$parts/00-lines.txt"
}

{
    echo "# Code Chi Tao acceptance report (make accept)"
    echo
    echo "- Commit: $commit"
    echo "- Date: $(date '+%Y-%m-%d %H:%M:%S %z')"
    echo "- Test run: crates/cli/tests/validation (these checks and cli's own tests of the built cctao, S-28), exit $rc"
    if [ -f "$parts/00-head.md" ]; then
        cat "$parts/00-head.md"
    else
        echo "- cctao and engines: not recorded (no case ran)"
    fi
    cat "$parts/sections.md"
    tested_lines
    echo
    echo "$(count PASS) passed, $failed failed, $not_run not run, $(count OFF) off"
} > "$parts/report.md" || not_written "could not assemble it"

mkdir -p "$(dirname "$report")" || not_written "could not make its folder"
cp "$parts/report.md" "$report" || not_written "could not copy it there"
echo "accept: report written to $report"
[ "$rc" -eq 0 ] || exit "$rc"
if [ "$failed" -ne 0 ]; then
    echo "accept: $failed checks failed (the report names each; a missing part is a failed check)" >&2
    exit 1
fi
if [ "$not_run" -ne 0 ]; then
    echo "accept: $not_run checks did not run (the report says why)" >&2
    echo "accept: make accept passes only when all ran (S-34)" >&2
    exit 3
fi
exit 0
