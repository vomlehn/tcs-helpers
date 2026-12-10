#!/bin/sh
#
# make-releases.sh: creates a GitHub release for each version of a project
# that has notes and a tag but no release yet, with the version's notes,
# docs/release-notes/<version>.md, as the release's.
#
#   make-releases.sh [DIRECTORY]
#
# DIRECTORY is the project's checkout, the current directory by default.
# A project's bin/make-releases runs this for it.
#
# It is for releases a project's tags have and its releases page does not:
# make publish-release, which publishes the packages too, is how a new
# version is released. A tag on its own is enough for the CHANGELOG's
# footer links, which point at releases/tag/vX.Y.Z and resolve whether or
# not a release exists; this gives that page the version's notes rather
# than just its commit.
#
# The notes are kept as files rather than taken from the CHANGELOG because
# a release may need a lede the CHANGELOG does not have, such as one saying
# that a version changed nothing a dependent sees.
#
# The versions are the notes there are, oldest first, so that the releases
# page reads in order, and the newest is marked latest, which gh would
# otherwise give to whichever was created last. A release that exists is
# left alone, so this can be run again after a tag and its notes are added.
# --verify-tag refuses a version whose tag is not there rather than
# creating the tag.
#
# Needs gh, authenticated with a token that has Contents: read and write
# on the repository. Without it every creation fails with "Resource not
# accessible by personal access token"; pushing over SSH works without
# that permission, so a working git push does not mean this will run.

set -eu

dir=${1:-.}
cd "$dir"
notes_dir=docs/release-notes
if [ ! -d "$notes_dir" ]; then
	echo "make-releases.sh: $(pwd) has no $notes_dir, the notes" \
		"each release is given" >&2
	exit 1
fi

# The versions with notes, oldest first: X.Y.Z.md, and nothing else there.
versions=$(find "$notes_dir" -maxdepth 1 -type f -name '*.md' \
	-exec basename {} .md \; |
	grep -E '^[0-9]+\.[0-9]+\.[0-9]+$' | sort -V)
if [ -z "$versions" ]; then
	echo "make-releases.sh: $notes_dir has no notes named X.Y.Z.md" >&2
	exit 1
fi
newest=$(printf '%s\n' "$versions" | tail -n 1)

for v in $versions; do
	if gh release view "v$v" > /dev/null 2>&1; then
		echo "v$v: release already exists, leaving it alone"
		continue
	fi
	latest=
	[ "$v" = "$newest" ] && latest=--latest
	# shellcheck disable=SC2086 # empty, or one word
	gh release create "v$v" --title "$v" \
		--notes-file "$notes_dir/$v.md" --verify-tag $latest
done
