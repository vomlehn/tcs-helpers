#!/bin/bash
# cts-queue-clean-build-output.sh: check that
# bin/cts-queue-clean-build-output removes build directories and the
# links that point at them, so that no dangling rust/target link is left
# to break the next check's build
# (2026-12-24: cargo failed with "Not a directory" on such a link).
#
# Usage: tests/cts-queue-clean-build-output.sh   (exit status 0 if every
# check passed)
set -u -e

here=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0

# check DESCRIPTION COMMAND...: run COMMAND, report and count a failure.
check() {
	local what=$1; shift
	if "$@"; then
		echo "ok: $what"
	else
		echo "FAILED: $what"; fail=1
	fi
}

mkdir -p "$tmp/target/release" "$tmp/rust/src" "$tmp/sub/target"
ln -s ../target "$tmp/rust/target"
touch "$tmp/rust/src/lib.rs"
"$here/bin/cts-queue-clean-build-output" "$tmp"

check "the target directory is removed" test ! -e "$tmp/target"
check "a nested target directory is removed" test ! -e "$tmp/sub/target"
check "the rust/target link is removed, not left dangling" \
	test ! -L "$tmp/rust/target"
check "sources are kept" test -f "$tmp/rust/src/lib.rs"
exit $fail
