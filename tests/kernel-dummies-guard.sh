#!/bin/bash
#
# Tests bin/kernel-dummies-guard, which every script that makes or removes
# the kernel's dummy devices sources first, through bin/mkvcan, the
# simplest of them. Nothing here needs root or a virtual machine: sudo and
# systemd-detect-virt are stand-ins on PATH, sudo saying what it was asked
# to run, and systemd-detect-virt saying the machine is a virtual one or not
# as each case asks. The scripts are copied, so that their modes can be
# changed without touching this checkout's.
#
#   tests/kernel-dummies-guard.sh

set -uo pipefail

here="$(cd -- "$(dirname -- "$0")" && pwd)"
bin="$here/../bin"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

set_=(mk-kernel-dummies rm-kernel-dummies kernel-dummies-guard
	mkgpio mki2c mkiio mkphc mkuinput mkusb mkv4l2 mkvcan phc-rule
	rmgpio rmi2c rmiio rmphc rmuinput rmusb rmv4l2 rmvcan uinput-rule
	usb-rule v4l2-rule)
mkdir "$work/bin" "$work/stand-ins"
for f in "${set_[@]}"; do
	cp "$bin/$f" "$work/bin/$f"
done
chmod 700 "$work/bin"/*
chmod 600 "$work/bin/kernel-dummies-guard" "$work/bin/uinput-rule" \
	"$work/bin/phc-rule" "$work/bin/usb-rule" "$work/bin/v4l2-rule"

cat > "$work/stand-ins/sudo" << 'EOF'
#!/bin/sh
echo "sudo was asked to run: $*"
EOF
# A virtual machine where TEST_VM is 1, and not one otherwise.
cat > "$work/stand-ins/systemd-detect-virt" << 'EOF'
#!/bin/sh
[ "${TEST_VM:-0}" = 1 ]
EOF
chmod 755 "$work/stand-ins"/*

failed=0

# Runs bin/mkvcan with the arguments given, as a virtual machine or not,
# and checks its status and that what it said holds a text.
#
# Arguments: what the case is; 1 for a virtual machine, 0 for not; the
# status wanted; the text wanted in what it said; the arguments.
case_() {
	local name="$1" vm="$2" status="$3" wanted="$4"
	shift 4
	local said got
	said="$(env -u TCS_DUMMIES_ON_THIS_HOST TEST_VM="$vm" \
		PATH="$work/stand-ins:$PATH" "$work/bin/mkvcan" "$@" 2>&1)"
	got=$?
	if [ "$got" -ne "$status" ] || [[ "$said" != *"$wanted"* ]]; then
		echo "FAIL: $name: status $got, wanted $status; said:" \
			"$said; wanted it to say: $wanted"
		failed=1
	else
		echo "ok: $name"
	fi
}

case_ "a machine that is not virtual is refused" 0 1 \
	"give --on-this-host first"
case_ "--on-this-host allows it, and is given again under sudo" 0 0 \
	"sudo was asked to run: -- $work/bin/mkvcan --on-this-host vcan5" \
	--on-this-host vcan5
case_ "a virtual machine is allowed with no flag" 1 0 \
	"sudo was asked to run: -- $work/bin/mkvcan vcan5" vcan5

chmod 755 "$work/bin/mkvcan"
case_ "a script others may run is refused" 1 1 "chmod go= $work/bin/mkvcan"
chmod 700 "$work/bin/mkvcan"
chmod 644 "$work/bin/uinput-rule"
case_ "a file of the set others may read is refused" 1 1 \
	"chmod go= $work/bin/uinput-rule"
chmod 600 "$work/bin/uinput-rule"

if [ "$failed" -ne 0 ]; then
	exit 1
fi
echo "kernel-dummies-guard: every case holds"
