#!/bin/sh
# test_one_tests.sh: the DIR-to-cargo mapping of test_one.sh for test targets and test files. Runs test_one.sh with
# CARGO=echo, so nothing builds or runs; each case compares the cargo command it would run. Exit 0 all pass, 1 any fail.
set -u
here=$(cd "$(dirname "$0")" && pwd)
fails=0

expect() {
    want=$1; dir=$2; args=${3:-}; group=${4:-integration}
    got=$(cd "$here/.." && CARGO=echo CARGO_TEST_ARGS=$args sh "$here/test_one.sh" "$dir" "$group")
    if [ "$got" = "$want" ]; then echo "ok    $dir $group ${args:+[$args]}"
    else echo "FAIL  $dir $group ${args:+[$args]}: got '$got', want '$want'"; fails=1; fi
}

refused() {
    dir=$1; group=$2; says=$3
    got=$(cd "$here/.." && CARGO=echo CARGO_TEST_ARGS= sh "$here/test_one.sh" "$dir" "$group"); rc=$?
    case "$rc:$got" in
        2:*"$says"*) echo "ok    refused $dir $group" ;;
        *) echo "FAIL  refused $dir $group: exit $rc, got '$got', want exit 2 saying '$says'"; fails=1 ;;
    esac
}

# A file inside a target's folder runs that target, filtered to the file's module.
expect "test -p cli --test world newer_engine_real::" crates/cli/tests/world/newer_engine_real.rs
# A dash argument is appended after the filter.
expect "test -p cli --test world newer_engine_real:: --nocapture" crates/cli/tests/world/newer_engine_real.rs --nocapture
# A bare name replaces the filter.
expect "test -p cli --test world check_runs" crates/cli/tests/world/newer_engine_real.rs check_runs
# The target's main.rs runs the whole target.
expect "test -p cli --test world" crates/cli/tests/world/main.rs
# A file in the validation target runs in release.
expect "test -p cli --release --test validation done_9_gitleaks::" crates/cli/tests/validation/done_9_gitleaks.rs
# A file directly under tests/ is its own target.
expect "test -p engines --test narrow" crates/engines/tests/narrow.rs
# A target folder still runs that target, as before.
expect "test -p cli --test world" crates/cli/tests/world

expect "test -p cli --lib app::integration::" crates/cli/src/app/integration
expect "test -p cli --lib app::integration::" crates/cli/src/app/integration/mod.rs
expect "test -p cli --lib app::integration::run_install_tests::" crates/cli/src/app/integration/run_install_tests.rs
expect "test -p cli --lib app::integration::run_install_tests::conditions_application_error_first" \
    crates/cli/src/app/integration/run_install_tests.rs conditions_application_error_first
expect "test -p cli --lib app::integration::run_install_tests:: --release" \
    crates/cli/src/app/integration/run_install_tests.rs --release
expect "test -p cli --lib app::integration::run_install_tests::conditions_application_error_first -- --nocapture" \
    crates/cli/src/app/integration/run_install_tests.rs "conditions_application_error_first -- --nocapture"
expect "test -p cli --lib app::output:: -- --skip integration::" crates/cli/src/app/output "" unit

refused crates/cli/src/app integration "under an integration folder"
refused crates/cli/src/integration_like integration "under an integration folder"
refused crates/cli/src/app/integration validation "runs its unit tests only"

exit $fails
