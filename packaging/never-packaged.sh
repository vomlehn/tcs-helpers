#!/bin/bash
# Refuses a package that holds any of the scripts that make and remove the
# kernel's dummy devices, which are never installed or packaged: they load
# kernel modules as root, and are run from a tcs-helpers checkout only (see
# "Kernel dummy devices" in README.md).
#
#   never-packaged.sh <package>...
#
# Each <package> is a .deb or an .rpm. The names refused are the set
# bin/kernel-dummies-guard lists, its one statement, read from it here.
# lint-packages.sh runs this.
set -euo pipefail

here="$(cd -- "$(dirname -- "$0")" && pwd)"
guard="$here/../bin/kernel-dummies-guard"

# The set, from the array the guard sets, without running the guard.
mapfile -t never < <(
	eval "$(sed -n '/^guard_set=(/,/)/p' "$guard")"
	# Set by the eval, which shellcheck cannot see into.
	# shellcheck disable=SC2154
	printf '%s\n' "${guard_set[@]}"
)
if [ "${#never[@]}" -eq 0 ]; then
	echo "never-packaged.sh: found no names in $guard's guard_set" >&2
	exit 2
fi

status=0
for package in "$@"; do
	case "$package" in
	*.deb) files="$(dpkg-deb --fsys-tarfile "$package" | tar -t)" ;;
	*.rpm) files="$(rpm -qlp "$package" 2> /dev/null)" ;;
	*)
		echo "never-packaged.sh: $package is neither a .deb nor an" \
			".rpm" >&2
		exit 2
		;;
	esac
	while IFS= read -r file; do
		for name in "${never[@]}"; do
			if [ "${file##*/}" = "$name" ]; then
				echo "never-packaged.sh: $package holds $file," \
					"one of the scripts that make the" \
					"kernel's dummy devices as root, which" \
					"are never packaged: take it out of" \
					"the package's install rule and file" \
					"list" >&2
				status=1
			fi
		done
	done <<< "$files"
done
exit "$status"
