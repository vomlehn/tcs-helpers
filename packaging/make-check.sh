#!/bin/sh
# Makes a package's installation check from check.sh.in and the package's
# fragment.
#
#   make-check.sh PACKAGE PREFIX "PROGRAM..." FRAGMENT OUTPUT
#
# PACKAGE is the package's name, PREFIX where it installs, such as
# /opt/tcs, PROGRAMS its programs, as installed in PREFIX/bin, FRAGMENT the
# package's own shell code, and OUTPUT the script to write, made executable.
# The fragment must define check_<program>, any "-" in the name made "_",
# for every program, and nothing is written unless it does: a program
# without a check would be one the script never tests. See check.sh.in for
# the check functions a fragment calls.
set -eu

if [ $# -ne 5 ]; then
	echo "usage: make-check.sh PACKAGE PREFIX \"PROGRAM...\" FRAGMENT" \
	     "OUTPUT" >&2
	exit 2
fi
package=$1
prefix=$2
programs=$3
fragment=$4
output=$5
here=$(cd "$(dirname "$0")" && pwd)

if [ ! -r "$fragment" ]; then
	echo "make-check.sh: $fragment, $package's checks, cannot be read" >&2
	exit 1
fi
if [ -z "$programs" ]; then
	echo "make-check.sh: $package has no programs to check: a package" \
	     "without programs needs no installation check" >&2
	exit 1
fi
status=0
for name in $programs; do
	function=check_$(echo "$name" | tr - _)
	if ! grep -q "^$function()" "$fragment"; then
		echo "make-check.sh: $fragment defines no $function(), the" \
		     "check of $package's program $name: add one" >&2
		status=1
	fi
done
if [ "$status" != 0 ]; then
	exit "$status"
fi

# Written beside the output and moved into place, so that a failure part
# way leaves no half-made script where a whole one is looked for.
mkdir -p "$(dirname "$output")"
sed -e "s|@PACKAGE@|$package|g" -e "s|@PREFIX@|$prefix|g" \
    -e "s|@PROGRAMS@|$programs|g" \
    -e "/^@CHECKS@\$/{r $fragment" -e "d;}" \
    "$here/check.sh.in" > "$output.new"
chmod 755 "$output.new"
mv "$output.new" "$output"
