#!/bin/bash
# cts-queue-usage.sh: check that cts-queue run without its SLOT or
# without any ITEM prints its usage and exits with status 2.
#
# cts-queue run with no arguments died with "$1: unbound variable", as
# `set -u` stopped it at `slot=$1`, and printed nothing of how to run it
# (2026-12-27). This test runs it with no arguments, with flags only,
# and with a slot but no item, and checks each run exits with status 2,
# says what was missing, prints the Usage lines of its header comment,
# and makes nothing in the queue directory.
#
# Usage: tests/cts-queue-usage.sh   (exit status 0 if every check
# passed)
set -u -e

here=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

export CTS_QUEUE_DIR=$tmp/queue
export CTS_WORK_DIR=$tmp/work
failures=0

# check WANT ARG...: run cts-queue with ARGs and check it exits with
# status 2, prints WANT and the usage on standard error, and leaves no
# queue directory behind.
check() {
	local want=$1 rc
	shift
	set +e
	"$here/bin/cts-queue" "$@" > "$tmp/out" 2> "$tmp/err"
	rc=$?
	set -e
	local what="cts-queue${*:+ $*}"
	if [ "$rc" -ne 2 ]; then
		echo "FAIL: $what exited with status $rc, not 2:"
		cat "$tmp/err"
		failures=$((failures + 1))
	fi
	if ! grep -qF "$want" "$tmp/err"; then
		echo "FAIL: $what didn't say \"$want\":"
		cat "$tmp/err"
		failures=$((failures + 1))
	fi
	if ! grep -q '^Usage: cts-queue .*SLOT ITEM\.\.\.$' "$tmp/err" ||
		! grep -q '^  --no-wait ' "$tmp/err"; then
		echo "FAIL: $what didn't print its usage:"
		cat "$tmp/err"
		failures=$((failures + 1))
	fi
	if grep -q 'unbound variable' "$tmp/err"; then
		echo "FAIL: $what stopped on an unbound variable:"
		cat "$tmp/err"
		failures=$((failures + 1))
	fi
	if [ -s "$tmp/out" ]; then
		echo "FAIL: $what wrote to standard output:"
		cat "$tmp/out"
		failures=$((failures + 1))
	fi
	if [ -e "$CTS_QUEUE_DIR" ]; then
		echo "FAIL: $what made the queue directory"
		failures=$((failures + 1))
		rm -rf "$CTS_QUEUE_DIR"
	fi
}

check "no SLOT or ITEM was given"
check "no SLOT or ITEM was given" --no-merge
check "no SLOT or ITEM was given" --batch --no-wait
check "SLOT slot1 was given but no ITEM" slot1
check "SLOT slot1 was given but no ITEM" --batch slot1

if [ "$failures" -ne 0 ]; then
	echo "$failures check(s) failed"
	exit 1
fi
echo "cts-queue prints its usage when its SLOT or ITEMs are missing"
