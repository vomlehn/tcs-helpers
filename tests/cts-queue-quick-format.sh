#!/bin/bash
# cts-queue-quick-format.sh: check that cts-queue's rust_format_check, one
# of the quick checks run before the 40-minute full check, fails on a Rust
# file the branch changes and rustfmt would lay out otherwise, passes on
# one laid out as rustfmt lays it out, and passes, noting it, on a file
# rustfmt can't read before a build (a module the build generates).
#
# The test makes a repository with origin/main and a branch, takes
# rust_format_check out of bin/cts-queue, and runs it in the repository.
# Nothing is fetched or pushed.
#
# Usage: tests/cts-queue-quick-format.sh   (exit status 0 if every check
# passed)
set -u -e

here=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
failures=0
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t
export GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t

# fail TEXT: report one failed check and count it.
fail() {
	echo "FAIL: $1" >&2
	failures=$((failures + 1))
}

# shellcheck source=/dev/null
source <(sed -n '/^rust_format_check()/,/^}/p' "$here/bin/cts-queue")

cd "$tmp"
git init -q -b main repo
cd repo
printf 'fn main() {}\n' > ok.rs
git add ok.rs
git commit -q -m base
git update-ref refs/remotes/origin/main HEAD
git checkout -q -b branch

# A file laid out as rustfmt lays it out passes.
printf 'fn f() {}\n' > good.rs
git add good.rs
git commit -q -m good
rust_format_check "$tmp/log1" || fail "a laid-out file failed"

# A file rustfmt can't read before a build passes, with a note.
printf 'mod generated;\nfn g() {}\n' > gen.rs
git add gen.rs
git commit -q -m gen
rust_format_check "$tmp/log2" || fail "an unreadable file failed"
grep -q 'could not read gen.rs' "$tmp/log2" ||
	fail "an unreadable file was not noted"

# A file laid out otherwise fails, with rustfmt's diff in the log.
printf 'fn  h( ) {}\n' > bad.rs
git add bad.rs
git commit -q -m bad
if rust_format_check "$tmp/log3"; then
	fail "a badly laid-out file passed"
fi
grep -q '^Diff in .*bad.rs' "$tmp/log3" || fail "no diff for bad.rs"

[ "$failures" -eq 0 ] && echo "cts-queue-quick-format: all checks passed"
exit "$failures"
