#!/bin/bash
#
# Tests packaging/install-tools.sh's usage line and its refusal of an option
# it does not know: a project's own options, PROJECT_OPTIONS, are shown in
# the usage line, and an unknown option is named. Each case reads the script
# as a project's bin/install-tools does, and stops at the options, so
# nothing is installed.
#
#   tests/install-tools-usage.sh

set -uo pipefail

here="$(cd -- "$(dirname -- "$0")" && pwd)"
script="$here/../packaging/install-tools.sh"
failed=0

# Reads the script as a project would, with the options given.
#
# Arguments: PROJECT_OPTIONS, or "-" to leave it unset; the options.
#
# The settings it makes are read by install-tools.sh, as a project's are,
# which shellcheck cannot see.
# shellcheck disable=SC2034
project() {
	local options="$1"
	shift
	(
		PROJECT=example
		if [ "$options" != - ]; then
			PROJECT_OPTIONS="$options"
		fi
		# The options are this function's own arguments, which the
		# script reads as a project's bin/install-tools passes them.
		# shellcheck source=/dev/null
		. "$script"
	) 2>&1
}

# Checks what a case said and its status.
#
# Arguments: what the case is; the status wanted; the text wanted in what
# it said; what it said; its status.
check() {
	if [ "$5" -eq "$2" ] && [[ "$4" == *"$3"* ]]; then
		echo "ok: $1"
	else
		echo "FAIL: $1: status $5 (wanted $2); said: $4"
		failed=1
	fi
}

said="$(project "[--kernel-dummies]" --help)"
check "the project's options are in the usage line" 0 \
	"usage: bin/install-tools [--dry-run] [--no-packaging] [--kernel-dummies]" \
	"$said" $?

said="$(project - --help)"
check "with none, the usage line ends at the shared options" 0 \
	"usage: bin/install-tools [--dry-run] [--no-packaging]" \
	"$said" $?
if [[ "$said" == *"[--no-packaging] "* ]]; then
	echo "FAIL: with none, the usage line ends in a space"
	failed=1
fi

said="$(project - --bogus)"
check "an unknown option is named" 2 \
	"--bogus is not an option of bin/install-tools" "$said" $?

if [ "$failed" -ne 0 ]; then
	exit 1
fi
echo "install-tools usage: every case holds"
