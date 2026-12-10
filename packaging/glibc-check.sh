#!/bin/sh
# Checks that no program or library in a package needs a newer C library
# than the oldest system the TCS packages are meant for.
#
#   glibc-check.sh <glibc> <package>...
#
# It is tcs-helpers', shared by the TCS projects, and run from its checkout
# by lint-packages.sh and release.sh. <glibc> is the newest glibc version a
# packaged file may need, such as 2.35, Ubuntu 22.04's, which
# packaging.mk's PACKAGE_GLIBC states; each <package> a .deb or an .rpm.
#
# A program needs a C library at least as new as the newest symbol version
# it was linked against, and the dynamic linker refuses to start it on an
# older one. Packages built on the developer's own, newer system need that
# system's glibc, and so do ones that, although built by `make
# portable-packages`, took a file Cargo built on the host: both have been
# found, and neither shows itself until the package is installed somewhere
# older. Every ELF file in each package is read for the GLIBC_ versions it
# names, and any newer than <glibc> fails the check, file by file.
#
# It needs readelf, from binutils, and dpkg-deb for a .deb, rpm2cpio and
# cpio for an .rpm; one that is missing is named, and the check fails,
# since a package that was not read cannot be said to be right.
set -eu

if [ $# -lt 2 ]; then
	echo "usage: glibc-check.sh <glibc> <package>..." >&2
	exit 2
fi
limit=$1
shift

# Says what is wrong and what to do, and stops.
#
# Arguments:
#   $@  The message, in as many words as it is given in.
fail() {
	echo "glibc-check.sh: $*" >&2
	exit 1
}

# Says whether a tool is installed, stopping with what to install if not.
#
# Arguments:
#   $1  The tool's command.
#   $2  The package it comes in, for the message.
need() {
	command -v "$1" > /dev/null 2>&1 ||
		fail "$1 is not installed, so the packages' C library" \
		     "versions cannot be checked: install $2"
}

need readelf binutils

# Each package is unpacked into a directory of its own under one that is
# taken away however this ends.
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

status=0
n=0
for package in "$@"; do
	[ -f "$package" ] ||
		fail "$package is not there: run make packages first"
	n=$((n + 1))
	tree=$work/$n
	mkdir "$tree"
	case $package in
	*.deb)
		need dpkg-deb dpkg-dev
		dpkg-deb -x "$package" "$tree"
		;;
	*.rpm)
		need rpm2cpio "rpm (sudo apt install rpm, or sudo dnf" \
			"install rpm)"
		need cpio cpio
		rpm2cpio "$package" | (cd "$tree" && cpio -idm --quiet)
		;;
	*)
		fail "$package is neither a .deb nor an .rpm"
		;;
	esac

	# readelf reads only ELF files, so that it failing on a file is how
	# one that is not, such as a page of documentation, is passed over.
	# Its version sections list what each file needs from the C library
	# as GLIBC_2.34 and the like, and GLIBC_PRIVATE, which is no version
	# and is left out by asking for a digit.
	found=$(find "$tree" -type f -print | while IFS= read -r file; do
		needs=$(readelf -W -V "$file" 2> /dev/null |
			grep -o 'GLIBC_[0-9][0-9.]*' |
			sed 's/^GLIBC_//' | sort -u -V | tail -n 1) || true
		[ -n "$needs" ] || continue
		newest=$(printf '%s\n%s\n' "$limit" "$needs" |
			sort -V | tail -n 1)
		if [ "$newest" != "$limit" ]; then
			echo "  ${file#"$tree"} needs glibc $needs"
		fi
	done)
	if [ -n "$found" ]; then
		echo "$(basename "$package") needs a C library newer than" \
		     "glibc $limit:"
		echo "$found"
		status=1
	fi
done

if [ "$status" = 0 ]; then
	echo "[OK] Nothing in the packages needs a C library newer than" \
	     "glibc $limit"
else
	echo "Build the packages with make portable-packages, and see that" \
	     "every Makefile takes what it packages from" \
	     "\$(CARGO_TARGET_DIR) when that is set, so that nothing built" \
	     "on this system gets in"
fi
exit $status
