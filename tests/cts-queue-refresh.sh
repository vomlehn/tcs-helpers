#!/bin/bash
# cts-queue-refresh.sh: check that cts-queue brings what is generated up
# to date before its checks: refresh_tree runs the project's make refresh,
# or make generate, python and c-runtime where the project has no refresh
# target; unlocked_check and locked_check run it before the quick checks,
# and those before the full check; and a failed refresh stops the checks,
# with the build output it made removed.
#
# Generated code read stale after a merge (a test's mission code made
# before main changed its source) failed checks that had nothing to do
# with the branch. The test takes the functions out of bin/cts-queue,
# puts stand-ins in place of quick_check, full_check and the helper
# cts-queue-clean-build-output that record when they ran, and runs them
# in directories whose Makefiles record each target made. Nothing is
# fetched, pushed or merged.
#
# Usage: tests/cts-queue-refresh.sh   (exit status 0 if every check
# passed)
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

# The functions under test, as cts-queue defines them.
# shellcheck source=/dev/null
source <(sed -n -e '/^refresh_tree()/,/^}/p' \
	-e '/^fresh_quick_check()/,/^}/p' -e '/^unlocked_check()/,/^}/p' \
	-e '/^locked_check()/,/^}/p' "$here/bin/cts-queue")

# The record of what ran, in order, one name a line.
ran=$tmp/ran

# quick_check LOG: stands in for cts-queue's, recording that it ran.
# Only the functions taken out of cts-queue call it, which shellcheck
# can't follow into, so its note that nothing does is turned off.
# shellcheck disable=SC2329
quick_check() {
	echo quick >> "$ran"
}

# full_check LOG: stands in for cts-queue's, recording that it ran. It
# is run in a child shell by locked_check, which gives it no variable of
# this one, so the record's path is written out.
eval "full_check() { echo full >> '$ran'; }"

# The helper cts-queue-clean-build-output, standing in for the real one,
# recording that it ran.
queue_bin=$tmp/bin
mkdir -p "$queue_bin"
printf '#!/bin/sh\necho clean >> "%s"\n' "$ran" \
	> "$queue_bin/cts-queue-clean-build-output"
chmod +x "$queue_bin/cts-queue-clean-build-output"

# The slot lock locked_check holds, as cts-queue's Q and slot name it.
Q=$tmp/queue
# locked_check reads slot, which shellcheck can't see: turned off as
# for quick_check.
# shellcheck disable=SC2034
slot=slot1
mkdir -p "$Q/slots"

# project DIR TARGET...: make a directory whose Makefile has each TARGET,
# recording its name when made; a TARGET written NAME=fail fails.
project() {
	local dir=$1 t
	shift
	mkdir -p "$dir"
	: > "$dir/Makefile"
	for t in "$@"; do
		printf '.PHONY: %s\n%s:\n\techo %s >> %s\n' \
			"${t%=fail}" "${t%=fail}" "${t%=fail}" "$ran" \
			>> "$dir/Makefile"
		case $t in
		*=fail) printf '\tfalse\n' >> "$dir/Makefile" ;;
		esac
	done
}

# expect WHAT TEXT: check that the record is TEXT, its lines joined with
# spaces, then empty it.
expect() {
	local got
	got=$(paste -sd' ' "$ran" 2>/dev/null || true)
	[ "$got" = "$2" ] || fail "$1: ran '$got', expected '$2'"
	: > "$ran"
}

# A project with make refresh: refresh_tree runs it, and only it.
project "$tmp/with" refresh generate python c-runtime
(cd "$tmp/with" && refresh_tree "$tmp/log1") ||
	fail "refresh_tree failed on a project with refresh"
expect "a project with refresh" "refresh"
grep -q '^== refresh' "$tmp/log1" || fail "the log has no refresh heading"

# A project without it: the three parts it makes.
project "$tmp/without" generate python c-runtime
(cd "$tmp/without" && refresh_tree "$tmp/log2") ||
	fail "refresh_tree failed on a project without refresh"
expect "a project without refresh" "generate python c-runtime"

# unlocked_check refreshes, then runs the quick checks, then the full.
(cd "$tmp/with" && unlocked_check "$tmp/log3") ||
	fail "unlocked_check failed"
expect "unlocked_check" "refresh quick full"

# locked_check does the same, the full check under the slot lock.
(cd "$tmp/with" && locked_check "$tmp/log4") || fail "locked_check failed"
expect "locked_check" "refresh quick full"

# A refresh that fails stops the checks, says so, and cleans up.
project "$tmp/broken" refresh=fail
if (cd "$tmp/broken" && unlocked_check "$tmp/log5"); then
	fail "unlocked_check passed after a failed refresh"
fi
expect "a failed refresh" "refresh clean"
grep -q '^REFRESH FAILED' "$tmp/log5" ||
	fail "a failed refresh is not in the log"
if (cd "$tmp/broken" && locked_check "$tmp/log6"); then
	fail "locked_check passed after a failed refresh"
fi
expect "a failed refresh, locked" "refresh clean"

# Quick checks that fail stop the full check, and clean up what the
# refresh built.
# shellcheck disable=SC2329
quick_check() {
	echo quick >> "$ran"
	return 1
}
if (cd "$tmp/with" && unlocked_check "$tmp/log7"); then
	fail "unlocked_check passed after failed quick checks"
fi
expect "failed quick checks" "refresh quick clean"
grep -q '^QUICK CHECKS FAILED' "$tmp/log7" ||
	fail "failed quick checks are not in the log"

[ "$failures" -eq 0 ] && echo "cts-queue-refresh: all checks passed"
exit "$failures"
