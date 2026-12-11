#!/bin/sh
# Tests make-check.sh and the installation checks it makes from
# check.sh.in, against stand-in programs, without installing anything.
#
#   test-check.sh
#
# `make check` runs it. Each case makes a package's check from a fragment
# of its own, runs it against stand-ins in a prefix of its own, and holds
# its output and exit status to what check.sh.in promises.
set -eu

here=$(cd "$(dirname "$0")" && pwd)

tmp=$(mktemp -d -t tcs-check-test.XXXXXXXXXX)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/prefix/bin" "$tmp/tmp"

# The stand-ins. good says hello, and fails if it can see a display or a
# HOME outside the check's own directory; bad exits 3; slow never ends;
# my-prog has a "-" in its name.
cat > "$tmp/prefix/bin/good" <<'EOF'
#!/bin/sh
if [ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]; then
	echo "a display is named"
	exit 1
fi
case $HOME in
*/home)
	;;
*)
	echo "HOME is $HOME"
	exit 1
	;;
esac
if [ "${1:-}" = write ]; then
	echo made > "$2"
fi
if [ "${1:-}" = refuse ]; then
	echo "no such thing"
	exit 1
fi
echo hello
EOF
printf '#!/bin/sh\necho broken\nexit 3\n' > "$tmp/prefix/bin/bad"
printf '#!/bin/sh\nexec sleep 30\n' > "$tmp/prefix/bin/slow"
printf '#!/bin/sh\necho "my-prog 1.0"\n' > "$tmp/prefix/bin/my-prog"
chmod 755 "$tmp/prefix/bin/"*

cat > "$tmp/fragment" <<'EOF'
check_good() {
	check good "runs"
	check_output good "says hello" hello
	check_refusal good "refuses" "no such thing" refuse
	check good "writes a file" write "$files/made"
	check_file good "wrote the file" "$files/made"
}

check_my_prog() {
	check_output my-prog "--version" "my-prog 1.0" --version
}

check_bad() {
	check bad "runs"
	check_output bad "says hello" hello
}

check_slow() {
	check slow "ends"
}
EOF

failures=0

# Fails the test, saying why, with the output in $tmp/out.
#
#   failed WHY
failed() {
	echo "test-check: $1" >&2
	sed 's/^/    /' "$tmp/out" >&2
	failures=$((failures + 1))
}

# Makes a check and runs it, keeping its output in $tmp/out.
#
#   try PROGRAMS [ARG...]
#
# Sets $status to the check's exit status.
try() {
	programs=$1
	shift
	"$here/make-check.sh" example /opt/tcs "$programs" "$tmp/fragment" \
		"$tmp/check"
	status=0
	TMPDIR=$tmp/tmp TCS_CHECK_LIMIT=1 DISPLAY=:0 "$tmp/check" \
		--prefix "$tmp/prefix" "$@" > "$tmp/out" 2>&1 || status=$?
}

# Holds the output to having a line.
#
#   has LINE
has() {
	if ! grep -qxF -- "$1" "$tmp/out"; then
		failed "no line \"$1\""
	fi
}

try "good my-prog"
[ "$status" = 0 ] || failed "passing checks exited $status, not 0"
has "ok: good runs"
has "ok: good says hello"
has "ok: good refuses"
has "ok: good writes a file"
has "ok: good wrote the file"
has "ok: my-prog --version"
has "example: all 6 checks passed"

try "good bad slow"
[ "$status" = 1 ] || failed "failing checks exited $status, not 1"
has "FAIL: bad runs: exited with status 3"
has "    broken"
has "FAIL: bad says hello: exited with status 3"
has "FAIL: slow ends: took longer than 1 seconds"
has "ok: good says hello"
has "example: 3 of 8 checks failed"

rm "$tmp/prefix/bin/my-prog"
try "good my-prog"
[ "$status" = 2 ] || failed "a missing program exited $status, not 2"
has "FAIL: my-prog installed: $tmp/prefix/bin/my-prog is missing or not\
 executable: install example again"
grep -q "^ok:" "$tmp/out" && failed "checks ran with a program missing"

try "good" --frobnicate
[ "$status" = 2 ] || failed "a bad option exited $status, not 2"

if [ -n "$(ls "$tmp/tmp")" ]; then
	echo "test-check: the checks left $(ls "$tmp/tmp") behind" >&2
	failures=$((failures + 1))
fi

status=0
"$here/make-check.sh" example /opt/tcs "good absent" "$tmp/fragment" \
	"$tmp/refused" > "$tmp/out" 2>&1 || status=$?
[ "$status" = 1 ] || failed "a program without a check made $status, not 1"
has "make-check.sh: $tmp/fragment defines no check_absent(), the check\
 of example's program absent: add one"
[ ! -e "$tmp/refused" ] || failed "a check was written for all that"

if [ "$failures" != 0 ]; then
	echo "test-check: $failures failures" >&2
	exit 1
fi
echo "test-check: the checks report and exit as check.sh.in says"
