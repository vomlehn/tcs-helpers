#!/bin/bash
# cts-queue-page-conflicts.sh: check that bin/cts-queue-merge leaves the
# conflicts of generated pages to one rebuild after the merge, in a commit
# of its own, and stops on any other conflict.
#
# cts-queue rebuilt the pages inside each merge commit, so a train
# rebuilt them at every merge whose pages conflicted, and a page that
# merged without a conflict could be left behind its merged source. This
# test makes a repository whose page.html is made from page.src, on one
# line so that any two changes to the source conflict in the page, and
# marks it linguist-generated in .gitattributes, as cts-queue-merge reads
# it. head.html is a page written by hand, not marked. Branches then
# change them in ways that conflict, and each case checks what
# cts-queue-merge did: its exit status, the commits it made, the files'
# contents and whether a merge is left under way. Nothing is fetched,
# pushed or merged on GitHub.
#
# Usage: tests/cts-queue-page-conflicts.sh   (exit status 0 if every
# check passed)
set -u -e

here=$(cd "$(dirname "$0")/.." && pwd)
merge=$here/bin/cts-queue-merge
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
log=$tmp/log
failures=0
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t
export GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t

# fail TEXT: report one failed check and count it.
fail() {
	echo "FAIL: $1" >&2
	failures=$((failures + 1))
}

# commit FILE TEXT MESSAGE: write TEXT, a line, to FILE and commit it.
commit() {
	echo "$2" > "$1"
	git add -- "$1"
	git commit -q -m "$3"
}

# subjects: print the subjects of the commits on the current branch that
# are not on main, oldest first, one per line.
subjects() {
	git log --reverse --format=%s main..HEAD
}

# under_way: succeed where a merge is left under way.
under_way() {
	git rev-parse -q --verify MERGE_HEAD > /dev/null
}

repo=$tmp/repo
git init -q -b main "$repo"
cd "$repo"
printf '%s\n' 'page.html linguist-generated' > .gitattributes
# The page is the source on one line, so that two changes to different
# lines of the source, which merge cleanly, conflict in the page.
printf '%s\n' '.PHONY: html' 'html: page.html' \
	'page.html: page.src' "	tr '\\n' ' ' < page.src > page.html" \
	> Makefile
printf '%s\n' one two three four five six seven > page.src
make -s html
echo '<head>hand</head>' > head.html
echo base > notes.txt
git add .
git commit -q -m base

# 1. Two branches each change the source and rebuild the page: the page
# conflicts, the source doesn't. The merge keeps this branch's page and
# commits; pages then makes it from the merged source in a commit of its
# own.
git checkout -q -b a main
sed -i 's/^one$/ONE/' page.src && make -s html
git commit -q -am "a changes the source"
git checkout -q -b b main
sed -i 's/^seven$/SEVEN/' page.src && make -s html
git commit -q -am "b changes the source"
: > "$log"
if "$merge" merge "$log" a "Merge a"; then
	[ "$(git log -1 --format=%s)" = "Merge a" ] &&
		[ "$(git rev-list --count --merges main..HEAD)" = 1 ] ||
		fail "1: the merge didn't make one merge commit: $(subjects)"
	grep -q '^page.html$' "$log" ||
		fail "1: the log doesn't name the page kept"
	"$merge" pages "$log" ||
		fail "1: pages failed: $(cat "$log")"
	[ "$(git log -1 --format=%s)" = \
		"Rebuild the generated HTML pages after merging" ] ||
		fail "1: the pages weren't rebuilt in a commit of their own"
	[ "$(cat page.html)" = "ONE two three four five six SEVEN " ] ||
		fail "1: the page isn't made from the merged source"
	[ "$(git show --format= --name-only HEAD)" = page.html ] ||
		fail "1: the rebuild commit holds more than the page"
	[ -z "$(git status --porcelain --untracked-files=no)" ] ||
		fail "1: tracked files were left changed"
else
	fail "1: a merge conflicting only in a page was refused: $(cat "$log")"
fi

# 2. pages when the pages are already up to date: no commit is made.
head=$(git rev-parse HEAD)
"$merge" pages "$log" || fail "2: pages failed on up-to-date pages"
[ "$(git rev-parse HEAD)" = "$head" ] ||
	fail "2: pages made a commit where no page changed"

# 3. A conflict in a file that is not a page: the merge is refused,
# aborted and the file named in the log.
git checkout -q -b c main
commit notes.txt "c's notes" "c changes the notes"
git checkout -q -b d main
commit notes.txt "d's notes" "d changes the notes"
head=$(git rev-parse HEAD)
: > "$log"
if "$merge" merge "$log" c; then
	fail "3: a conflict in notes.txt was resolved"
else
	under_way && fail "3: the refused merge was left under way"
	[ "$(git rev-parse HEAD)" = "$head" ] ||
		fail "3: the refused merge moved HEAD"
	grep -q '^notes.txt$' "$log" ||
		fail "3: the log doesn't name notes.txt"
fi

# 4. A conflict in an .html file not marked as generated: refused, as any
# file a person writes.
git checkout -q -b e main
commit head.html "<head>e</head>" "e changes the head"
git checkout -q -b f main
commit head.html "<head>f</head>" "f changes the head"
: > "$log"
if "$merge" merge "$log" e; then
	fail "4: a conflict in head.html, not marked generated, was resolved"
else
	under_way && fail "4: the refused merge was left under way"
	grep -q '^head.html$' "$log" ||
		fail "4: the log doesn't name head.html"
fi

# 5. The attribute's other spelling, linguist-generated=true, marks a
# page too.
git checkout -q -b g main
printf '%s\n' 'page.html linguist-generated=true' > .gitattributes
git commit -q -am "g spells the attribute =true"
git checkout -q -b h g
sed -i 's/^two$/TWO/' page.src && make -s html
git commit -q -am "h changes the source"
git checkout -q -b i g
sed -i 's/^six$/SIX/' page.src && make -s html
git commit -q -am "i changes the source"
: > "$log"
"$merge" merge "$log" h ||
	fail "5: a page marked linguist-generated=true wasn't resolved"

# 6. pages where make html fails: refused, and tracked files restored.
git checkout -q -b j main
sed -i 's/^one$/uno/' page.src
git commit -q -am "j changes the source"
chmod a-r page.src
head=$(git rev-parse HEAD)
: > "$log"
if "$merge" pages "$log" 2> /dev/null; then
	fail "6: pages passed where make html failed"
else
	[ "$(git rev-parse HEAD)" = "$head" ] ||
		fail "6: a failed build made a commit"
	grep -q 'could not be built' "$log" ||
		fail "6: the log doesn't say the pages could not be built"
fi
chmod u+r page.src
git checkout -q -- .

# 7. pages where make html changes a tracked file that is not a page:
# refused, and the file restored.
git checkout -q -b k main
printf '%s\n' '.PHONY: html' 'html: page.html' \
	'	echo changed > notes.txt' 'page.html: page.src' \
	"	tr '\\n' ' ' < page.src > page.html" > Makefile
git commit -q -am "k's html target writes notes.txt"
head=$(git rev-parse HEAD)
: > "$log"
if "$merge" pages "$log"; then
	fail "7: pages committed a change to notes.txt"
else
	[ "$(git rev-parse HEAD)" = "$head" ] ||
		fail "7: the refused rebuild made a commit"
	[ "$(cat notes.txt)" = base ] ||
		fail "7: notes.txt wasn't restored"
	grep -q '^notes.txt$' "$log" ||
		fail "7: the log doesn't name notes.txt"
fi

# 8. pages where make html doesn't build a page git tracks: refused, and
# the page restored rather than committed as deleted.
git checkout -q -b l main
printf '%s\n' '.PHONY: html' 'html:' > Makefile
git commit -q -am "l's html target builds nothing"
head=$(git rev-parse HEAD)
: > "$log"
if "$merge" pages "$log"; then
	fail "8: pages passed where page.html was not built"
else
	[ "$(git rev-parse HEAD)" = "$head" ] ||
		fail "8: the refused rebuild made a commit"
	[ -e page.html ] || fail "8: page.html wasn't restored"
	grep 'did not build' "$log" | grep -q ' page.html$' ||
		fail "8: the log doesn't name page.html"
fi

# 9. A wrong call: usage, exit status 2.
status=0
"$merge" pages > /dev/null 2>&1 || status=$?
[ "$status" = 2 ] || fail "9: pages without LOG exited $status, not 2"

if [ "$failures" -gt 0 ]; then
	echo "cts-queue-page-conflicts: $failures check(s) failed" >&2
	exit 1
fi
echo "cts-queue-page-conflicts: all checks passed"
