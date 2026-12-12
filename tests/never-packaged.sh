#!/bin/bash
#
# Tests packaging/never-packaged.sh: a .deb holding one of the kernel
# dummy-device scripts is refused, naming it, and one without is passed.
# The packages are built here with dpkg-deb, and hold nothing but a file
# or two.
#
#   tests/never-packaged.sh

set -uo pipefail

here="$(cd -- "$(dirname -- "$0")" && pwd)"
check="$here/../packaging/never-packaged.sh"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

failed=0

# Builds a .deb holding /opt/tcs/bin/<name> for each name given.
#
# Arguments: the package's file name; the names of the files it holds.
deb() {
	local out="$1" root="$work/root-${1%.deb}"
	shift
	mkdir -p "$root/DEBIAN" "$root/opt/tcs/bin"
	printf '%s\n' "Package: example" "Version: 1.0" \
		"Architecture: all" "Maintainer: nobody <nobody@example.com>" \
		"Description: a test package" > "$root/DEBIAN/control"
	for name in "$@"; do
		: > "$root/opt/tcs/bin/$name"
	done
	dpkg-deb --root-owner-group --build "$root" "$work/$out" > /dev/null
}

deb clean.deb tcs-sim
deb holds.deb tcs-sim mkvcan

if said="$("$check" "$work/clean.deb" 2>&1)"; then
	echo "ok: a package without them passes"
else
	echo "FAIL: a package without them was refused: $said"
	failed=1
fi
if said="$("$check" "$work/holds.deb" 2>&1)"; then
	echo "FAIL: a package holding mkvcan passed"
	failed=1
elif [[ "$said" != *"holds ./opt/tcs/bin/mkvcan"* ]]; then
	echo "FAIL: the refusal did not name the file: $said"
	failed=1
else
	echo "ok: a package holding mkvcan is refused, naming it"
fi

if [ "$failed" -ne 0 ]; then
	exit 1
fi
echo "never-packaged: every case holds"
