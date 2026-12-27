#!/bin/bash
# cts-queue-copy-references.sh: check that bin/cts-queue-copy-references
# copies fetched, untracked reference files and leaves tracked ones
# alone.
#
# A train once copied a stale references/Makefile over the tracked one,
# failing every check (2026-12-26, train 1730). This test makes a
# checkout tracking references/Makefile, a source directory with another
# Makefile and an untracked schema, and checks the copy.
#
# Usage: tests/cts-queue-copy-references.sh   (exit status 0 if it passed)
set -u -e

here=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
failures=0

# fail TEXT: report one failed check and count it.
fail() {
	echo "FAIL: $1" >&2
	failures=$((failures + 1))
}

git init -q "$tmp/repo"
mkdir "$tmp/repo/references" "$tmp/src"
echo tracked > "$tmp/repo/references/Makefile"
git -C "$tmp/repo" add references/Makefile
git -C "$tmp/repo" -c user.name=t -c user.email=t@t commit -q -m m
echo stale > "$tmp/src/Makefile"
echo schema > "$tmp/src/x.xsd"

"$here/bin/cts-queue-copy-references" "$tmp/src" "$tmp/repo/references"

[ "$(cat "$tmp/repo/references/Makefile")" = tracked ] ||
	fail "the tracked Makefile was overwritten"
[ "$(cat "$tmp/repo/references/x.xsd" 2>/dev/null)" = schema ] ||
	fail "the untracked schema was not copied"
[ -z "$(git -C "$tmp/repo" status --porcelain -uno)" ] ||
	fail "tracked files changed"

[ "$failures" = 0 ] && echo "cts-queue-copy-references: passed"
exit "$failures"
