#!/bin/bash
# cts-queue-train-lock.sh: check that cts-queue's batch runs exclude one
# another through slots/train.lock.
#
# Every batch run makes its integration worktree at the one path
# tcs-xtce-train; two at once deleted each other's worktree mid-check
# (2026-12-21, trains 2100 and 2117). The fix holds slots/train.lock for
# the whole batch run. This test holds that lock from another process and
# checks that a batch run started meanwhile does not proceed (with
# --no-wait it is refused), and that once the lock is released, batch
# runs go ahead and release it in turn.
#
# Runs against empty, temporary queue and work directories, through
# CTS_QUEUE_DIR and CTS_WORK_DIR, with no items, so nothing is checked,
# merged or pushed. Fifos order the steps; nothing waits on a timer.
#
# Usage: tests/cts-queue-train-lock.sh   (exit status 0 if every check
# passed)
set -u -e

here=$(cd "$(dirname "$0")/.." && pwd)
queue=$here/bin/cts-queue
tmp=$(mktemp -d)
holder=
trap 'exec 3>&- 2>/dev/null || true
	[ -n "$holder" ] && kill "$holder" 2>/dev/null || true
	rm -rf "$tmp"' EXIT

export CTS_QUEUE_DIR=$tmp/queue
export CTS_WORK_DIR=$tmp/work
mkdir -p "$CTS_QUEUE_DIR/slots" "$CTS_WORK_DIR"
failures=0

# fail TEXT: report one failed check and count it.
fail() {
	echo "FAIL: $1" >&2
	failures=$((failures + 1))
}

# run_queue: run a batch run with --no-wait, printing its exit status;
# the results file shows what it reported. Its one item has no worktree
# (cts-queue refuses a run with no items), and the checkout has no
# GitHub origin, so a run that takes the lock reports that and ends.
run_queue() {
	local rc=0
	"$queue" --batch --no-wait slott -:nothing > /dev/null 2>&1 || rc=$?
	echo "$rc"
}

# 1. While another process holds the lock, a batch run is refused.
mkfifo "$tmp/ready" "$tmp/release"
# The holder: a subshell that takes the lock, says so, and ends, which
# releases the lock, once it is told to.
(
	exec 5> "$CTS_QUEUE_DIR/slots/train.lock"
	flock 5
	echo held > "$tmp/ready"
	read -r _ < "$tmp/release"
) &
holder=$!
# One blocking read: the holder writes only once it holds the lock.
read -r _ < "$tmp/ready"
rc=$(run_queue)
[ "$rc" = 1 ] || fail "a batch run while the lock was held exited $rc, not 1"
grep -q 'queue slott: refused: another batch run holds' \
	"$CTS_QUEUE_DIR/results.txt" ||
	fail "a batch run while the lock was held did not say it was refused"
grep -q 'queue slott: done' "$CTS_QUEUE_DIR/results.txt" &&
	fail "a batch run went ahead while the lock was held"

# 2. Once the lock is released, a batch run goes ahead.
exec 3> "$tmp/release"
echo go >&3
exec 3>&-
wait "$holder"
holder=
: > "$CTS_QUEUE_DIR/results.txt"
rc=$(run_queue)
[ "$rc" = 0 ] || fail "a batch run with the lock free exited $rc, not 0"
grep -q 'queue slott: done' "$CTS_QUEUE_DIR/results.txt" ||
	fail "a batch run with the lock free did not finish"

# 3. A finished batch run released the lock: the next one goes ahead too.
: > "$CTS_QUEUE_DIR/results.txt"
rc=$(run_queue)
[ "$rc" = 0 ] || fail "a second batch run exited $rc, not 0: lock kept?"

if [ "$failures" -gt 0 ]; then
	echo "cts-queue-train-lock: $failures check(s) failed" >&2
	exit 1
fi
echo "cts-queue-train-lock: all checks passed"
