# Publishing the website, per spec/monorepo-github-pages/index.md.
#
# opcs-rust.github.io/ is maintained here, in the monorepo. `git subtree
# split` replays that directory's history as standalone commits; they are
# fast-forwarded into the sibling read-only export repo
# ../opcs-rust.github.io (never edit it directly), which is pushed to
# github.com/opcs-rust/opcs-rust.github.io, whose deploy workflow publishes
# https://opcs-rust.github.io.

PAGES_PREFIX := opcs-rust.github.io
PAGES_SIBLING := ../opcs-rust.github.io

.PHONY: publish github-pages ci-minimum-supported-rust-version test-coverage test-benchmarks smoke test-changed ci-fast test-ci-local install-hooks container-check container-build container-test container-scan container-independence

publish:
	@git diff --quiet --ignore-submodules HEAD -- $(PAGES_PREFIX) \
		|| { echo "error: uncommitted changes in $(PAGES_PREFIX); commit them first"; exit 1; }
	@test -d $(PAGES_SIBLING)/.git \
		|| { echo "error: no sibling export repo at $(PAGES_SIBLING); see spec/monorepo-github-pages"; exit 1; }
	rev="$$(git subtree split -q --prefix=$(PAGES_PREFIX))" && \
		git -C $(PAGES_SIBLING) fetch -q "$(CURDIR)" "$$rev" && \
		git -C $(PAGES_SIBLING) merge -q --ff-only FETCH_HEAD && \
		git -C $(PAGES_SIBLING) push origin main

# Same as publish; kept as the standalone script form.
github-pages:
	bin/make-github-pages

# Check and test on Rust N-2 (the MSRV) and N-1; see bin/make-ci-minimum-supported-rust-version.
ci-minimum-supported-rust-version:
	bin/make-ci-minimum-supported-rust-version

# cargo-llvm-cov line coverage with a 99% floor; see bin/test-coverage.
test-coverage:
	bin/test-coverage

# Criterion benchmarks in test mode; see bin/test-benchmarks.
test-benchmarks:
	bin/test-benchmarks

# Cheap-first local smoke checks; see bin/ci-local and spec/tests/optimizations/index.md.
smoke:
	bin/ci-local --smoke

# Classify changed files and run only affected local checks.
test-changed:
	bin/ci-local --changed

# Full local check pass without coverage, website build, or MSRV.
ci-fast:
	bin/ci-local --fast

# Self-tests for bin/ci-changes, bin/ci-local, and .githooks/pre-push.
test-ci-local:
	bin/test-ci-local

# Point this clone at the versioned .githooks/ directory.
install-hooks:
	bin/install-hooks

# Rootless Podman container targets (spec/containerization-with-podman/index.md).
container-check:
	bin/check-container

container-build:
	bin/container build

container-test:
	bin/container test

container-scan:
	bin/container scan

container-independence:
	bin/container independence
