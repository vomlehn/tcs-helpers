#!/bin/bash
# cts-queue-via-link.sh: check that cts-queue finds its helpers when it
# is run through a symbolic link in another directory.
#
# The queue directory's cts-queue.sh is a link to tcs-helpers'
# bin/cts-queue (2026-12-26). cts-queue looked for its helpers beside
# "$0", the link, where they aren't, so every finished check would have
# failed to clean its build output. This test runs cts-queue through a
# link in an empty directory, with no slot given: past the helper check
# it stops on the missing slot argument, so a run that found its helpers
# says nothing about them.
#
# Usage: tests/cts-queue-via-link.sh   (exit status 0 if the check
# passed)
set -u -e

here=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

ln -s "$here/bin/cts-queue" "$tmp/cts-queue.sh"
export CTS_QUEUE_DIR=$tmp/queue
export CTS_WORK_DIR=$tmp/work
set +e
"$tmp/cts-queue.sh" > "$tmp/out" 2>&1
set -e
if grep -q "helper" "$tmp/out"; then
	echo "FAIL: cts-queue run through a link didn't find its helpers:"
	cat "$tmp/out"
	exit 1
fi
echo "cts-queue finds its helpers through a link"
