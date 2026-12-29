#!/bin/bash
# pre-commit-python-layout.sh: check that the pre-commit hook runs a
# project's python-layout target on the staged files, refuses the commit
# when the target fails, and lets it through when the target passes.
#
# The hook gained the step on 2026-12-28, after Python layout faults
# reached tcs-xtce's merge queue and failed whole trains there. The test
# makes a repository whose Makefile has a python-layout target that fails
# while a file named "bad" is staged, and commits through the hook.
#
# Usage: tests/pre-commit-python-layout.sh   (exit status 0 if the check
# passed)
set -u -e

here=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

cd "$tmp"
git init -q
git config user.name test
git config user.email test@example.invalid
git config core.hooksPath "$here/githooks"
# The target fails when "bad" is staged, and says what it was given.
cat > Makefile <<'EOF'
.PHONY: python-layout
python-layout:
	@echo "python-layout $(PYTHON_LAYOUT)" >> layout.log
	@! git diff --cached --name-only | grep -qx bad
EOF
git add Makefile
git -c core.hooksPath=/dev/null commit -q -m start

echo good > good
git add good
if ! git commit -q -m good > out 2>&1; then
	echo "FAIL: the hook refused a commit python-layout passes:"
	cat out
	exit 1
fi
if ! grep -qx "python-layout --staged" layout.log; then
	echo "FAIL: the hook didn't run python-layout with --staged:"
	cat layout.log
	exit 1
fi

echo bad > bad
git add bad
if git commit -q -m bad > out 2>&1; then
	echo "FAIL: the hook let through a commit python-layout refuses"
	exit 1
fi
echo "the pre-commit hook runs python-layout on staged files"
