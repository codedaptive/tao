# Code Chi Tao workspace targets called by codeteam's zone.mk and by agents.
# MAKEFILES=<codeteam>/zone/zone.mk supplies zone-test, zone-test-one, zone-test-status and warm.
CARGO ?= cargo
# The advisory database the tests and make accept's cargo-audit check read (SPEC-platforms, The home folder); cctao
# never reads it. The default is the copy `cargo audit update-db` fetches; name another with TAO_TEST_ADVISORY_DB=<dir>.
TAO_TEST_ADVISORY_DB ?= $(HOME)/.cargo/advisory-db
export TAO_TEST_ADVISORY_DB
.PHONY: test-one test-group check check-cross test accept windows-run linux-run ci-status

# Three kinds of test: GROUP=unit (default), integration or validation; scripts/test_one.sh says what each runs.
GROUP ?= unit
test-one:
	@CARGO="$(CARGO)" CARGO_TEST_ARGS="$(CARGO_TEST_ARGS)" sh "$(CURDIR)/scripts/test_one.sh" "$(DIR)" "$(GROUP)"

test-group:
	@rc=0; for d in crates/*/; do [ -f "$$d/Cargo.toml" ] || continue; \
	  CARGO="$(CARGO)" sh "$(CURDIR)/scripts/test_one.sh" "$${d%/}" "$(GROUP)" || rc=1; \
	done; exit $$rc

check:
	$(CARGO) check --workspace --all-targets

# The type-check for Windows and Linux from this Mac (PLAN-finish-tao step 3: Linux needs only a type-check; Windows
# code behind cfg(windows) is caught here before a gammaAI run). Each target's standard library must be installed.
CROSS_TARGETS ?= x86_64-pc-windows-msvc x86_64-unknown-linux-gnu
check-cross:
	@rc=0; for t in $(CROSS_TARGETS); do $(CARGO) check --workspace --all-targets --target $$t || rc=1; done; exit $$rc

test:
	@$(MAKE) --no-print-directory test-group GROUP=$(GROUP)

# The Done list (mission, Done 1-10): the built cctao with the real engines, on throwaway repositories
# (crates/cli/tests/validation, lane-written; release, as every validation target). scripts/accept.sh runs it
# and writes the report to ACCEPT_REPORT (S-31); the default is inside the repository, so it names no team path.
ACCEPT_REPORT ?= $(CURDIR)/target/accept-report.md
accept:
	@CARGO="$(CARGO)" CARGO_TEST_ARGS="$(CARGO_TEST_ARGS)" sh "$(CURDIR)/scripts/accept.sh" "$(ACCEPT_REPORT)"

# The whole suite on the Windows machine (WINDOWS_HOST, default gammaAI), at COMMIT (default develop):
# scripts/windows_run.sh says how. Output in target/windows-run/<short>/out/.
COMMIT ?= develop
windows-run:
	@sh "$(CURDIR)/scripts/windows_run.sh" "$(COMMIT)"

# The whole suite on Linux, under WSL on the same machine (LINUX_HOST, default gammaAI), at COMMIT (default develop):
# scripts/linux_run.sh says how. Output in target/linux-run/<short>/out/.
linux-run:
	@sh "$(CURDIR)/scripts/linux_run.sh" "$(COMMIT)"

# The latest GitHub Actions runs of the whole suite on Windows, Linux and macOS (.github/workflows/ci.yml).
ci-status:
	@gh run list --workflow ci.yml --limit 6

ifeq ($(GROUP),unit)
ZONE_TEST = $(CARGO) test --workspace --lib -- --skip integration::
else
ZONE_TEST = $(MAKE) --no-print-directory test-group GROUP=$(GROUP)
endif
