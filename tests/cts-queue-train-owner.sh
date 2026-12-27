#!/bin/bash
# cts-queue-train-owner.sh: check that a batch run of cts-queue reads the
# GitHub owner it names in merge commits from the tcs-xtce checkout's
# origin, and refuses a train, before touching any item, where origin is
# not on GitHub.
#
# The owner was written into the script, which tcs-helpers, being public,
# should not carry; it is now read from origin's URL. This test makes a
# tcs-xtce checkout whose origin is first a local path, then a GitHub URL,
# and runs a batch of one item that has no worktree: with the local path
# the train is refused and the item never prepared; with the GitHub URL
# the item is prepared, which reports that it has no worktree. Nothing is
# fetched, pushed or merged.
#
# Usage: tests/cts-queue-train-owner.sh   (exit status 0 if every check
# passed)
set -u -e

here=$(cd "$(dirname "$0")/.." && pwd)
queue=$here/bin/cts-queue
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

export CTS_QUEUE_DIR=$tmp/queue
export CTS_WORK_DIR=$tmp/work
mkdir -p "$CTS_QUEUE_DIR/slots" "$CTS_WORK_DIR"
git init -q "$CTS_WORK_DIR/tcs-xtce"
results=$CTS_QUEUE_DIR/results.txt
failures=0

# fail TEXT: report one failed check and count it.
fail() {
	echo "FAIL: $1" >&2
	failures=$((failures + 1))
}

# 1. An origin that is not on GitHub: the train is refused at once.
git -C "$CTS_WORK_DIR/tcs-xtce" remote add origin /nowhere/tcs-xtce.git
"$queue" --batch slott -:nothing > /dev/null 2>&1 || true
grep -q "not a GitHub repository" "$results" ||
	fail "a train with origin /nowhere/tcs-xtce.git was not refused"
grep -q "no worktree" "$results" &&
	fail "a train with an origin not on GitHub prepared an item"

# 2. A GitHub origin: the train goes on to prepare its item.
: > "$results"
git -C "$CTS_WORK_DIR/tcs-xtce" remote set-url origin \
	git@github.com:example/tcs-xtce.git
"$queue" --batch slott -:nothing > /dev/null 2>&1 || true
grep -q "not a GitHub repository" "$results" &&
	fail "a train with a GitHub origin was refused"
grep -q "nothing: no worktree" "$results" ||
	fail "a train with a GitHub origin did not prepare its item"

if [ "$failures" -gt 0 ]; then
	echo "cts-queue-train-owner: $failures check(s) failed" >&2
	exit 1
fi
echo "cts-queue-train-owner: all checks passed"
