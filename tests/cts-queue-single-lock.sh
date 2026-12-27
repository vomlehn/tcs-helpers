#!/bin/bash
# cts-queue-single-lock.sh: check that a single-item run of cts-queue
# waits for its slot before it touches the item (merging main into it),
# not only before the full check.
#
# Merging main in before waiting let an item ahead in the queue merge
# meanwhile, so the waiting item's whole check (about 40 minutes) was
# thrown away as "main moved" (2026-12-24, reason-absent behind
# contradictory-70-text). This test holds the slot from another process,
# starts a single run of an item that has no worktree, and checks the
# order of what the run reports: "waiting for" the slot first, then,
# only after the holder has said it is releasing the slot, "no worktree"
# (which preparing the item reports). Before the fix, "no worktree" came
# first, with no waiting.
#
# The results file is made a fifo, read in order, so the steps are
# ordered by the reports themselves; nothing waits on a timer.
#
# Usage: tests/cts-queue-single-lock.sh   (exit status 0 if every check
# passed)
set -u -e

here=$(cd "$(dirname "$0")/.." && pwd)
queue=$here/bin/cts-queue
tmp=$(mktemp -d)
holder=
run=
trap 'exec 4>&- 2>/dev/null || true
	[ -n "$holder" ] && kill "$holder" 2>/dev/null || true
	[ -n "$run" ] && kill "$run" 2>/dev/null || true
	rm -rf "$tmp"' EXIT

export CTS_QUEUE_DIR=$tmp/queue
export CTS_WORK_DIR=$tmp/work
mkdir -p "$CTS_QUEUE_DIR/slots" "$CTS_WORK_DIR"
mkfifo "$CTS_QUEUE_DIR/results.txt" "$tmp/ready" "$tmp/release"
# Read and write, so that opening it doesn't wait for a writer and it
# stays open between the run's reports.
exec 4<> "$CTS_QUEUE_DIR/results.txt"
failures=0

# fail TEXT: report one failed check and count it.
fail() {
	echo "FAIL: $1" >&2
	failures=$((failures + 1))
}

# next: print the next report, without its time stamp.
next() {
	local line
	read -r line <&4
	echo "${line#* * }"
}

# The holder: a subshell that takes the slot's lock, says so, waits to be
# told to release it, reports that it is releasing it, and ends, which
# releases the lock.
(
	exec 5> "$CTS_QUEUE_DIR/slots/slott.lock"
	flock 5
	echo held > "$tmp/ready"
	read -r _ < "$tmp/release"
	echo "x x HOLDER RELEASING" > "$CTS_QUEUE_DIR/results.txt"
) &
holder=$!
read -r _ < "$tmp/ready"
"$queue" slott -:nothing > /dev/null 2>&1 &
run=$!

got=$(next)
case $got in
*"waiting for slott"*) ;;
*) fail "the run's first report was '$got', not that it waits" ;;
esac
exec 3> "$tmp/release"
echo go >&3
exec 3>&-
got=$(next)
[ "$got" = "HOLDER RELEASING" ] ||
	fail "'$got' was reported while another process held the slot"
got=$(next)
case $got in
*"no worktree"*) ;;
*) fail "after the slot was released the run reported '$got'" ;;
esac
wait "$holder" || true
holder=
wait "$run" || true
run=

if [ "$failures" -gt 0 ]; then
	echo "cts-queue-single-lock: $failures check(s) failed" >&2
	exit 1
fi
echo "cts-queue-single-lock: all checks passed"
