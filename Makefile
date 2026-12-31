# tcs-helpers: one copy of what the tcs projects share for packaging, used
# from this checkout rather than installed.
#
#   make index.html  write index.html from README.md
#   make hooks       have git run githooks/pre-commit here, which keeps
#                    index.html up to date in each commit
#   make check       shellcheck every script, compile
#                    third-party-notices.py, test
#                    install-packages.sh's choice of installer,
#                    self-test operational-names, release-set and
#                    rust-current, build, lint and test
#                    tcs-copy-check, and test cts-queue
#   make copy-check  report passages that share eight or more words in a
#                    row with a third-party source (README.md, "The
#                    copy check"); make check runs it too
#   make uninstall   remove what make install put in ~/bin and ~/lib in
#                    version 0.1.0, which installed it
#
# A project finds this checkout beside itself, as ../tcs-helpers, or
# wherever its TCS_HELPERS says: see README.md.

# Where version 0.1.0's `make install` put things, which is what uninstall
# removes: ~/bin/tcs-helpers and ~/lib/tcs-helpers, or the same under the
# PREFIX, BINDIR and DATADIR that install was given.
PREFIX  ?= $(HOME)
BINDIR  ?= $(PREFIX)/bin
DATADIR ?= $(PREFIX)/lib/tcs-helpers

.PHONY: all
all:
	@echo "Nothing to build: tcs-helpers is used from this checkout."
	@echo "See make help and README.md."

.PHONY: help
help:
	@sed -n 's/^#   //p' Makefile

# README.md is the documentation; index.html is it as a page of its own,
# the one a web server gives for the directory, with pandoc's --standalone
# giving it a head and a title: README.md's own first heading, made the
# page's title, with a table of contents under it.
index.html: README.md pages/pandoc-head.html
	pandoc --standalone --shift-heading-level-by=-1 --toc --toc-depth=3 \
		--include-in-header=pages/pandoc-head.html \
		--metadata toc-title=Contents --metadata pagetitle=tcs-helpers \
		README.md -o index.html

.PHONY: hooks
hooks:
	git config core.hooksPath githooks

# The tcs-xtce checkout whose references directory holds the sources the
# copy check reads, and how copy-check chooses its files: --tracked for
# every file git tracks; the pre-commit hook gives --staged.
TCS_XTCE   ?= ../tcs-xtce
COPY_CHECK ?= --tracked

.PHONY: copy-check
copy-check:
	bin/tcs-copy-check --references "$(TCS_XTCE)/references" $(COPY_CHECK)

.PHONY: check
check: copy-check
	shellcheck bin/tcs-helpers bin/html-pages bin/tcs-copy-check \
		githooks/pre-commit \
		packaging/lint-packages.sh \
		packaging/debian-files.sh packaging/build-deb.sh \
		packaging/install-packages.sh packaging/glibc-check.sh \
		packaging/test-install-packages.sh packaging/release.sh \
		packaging/install-tools.sh packaging/make-releases.sh \
		packaging/make-check.sh packaging/test-check.sh
	packaging/test-install-packages.sh
	packaging/test-check.sh
	python3 -I -c 'import sys; compile(open(sys.argv[1]).read(), \
		sys.argv[1], "exec")' packaging/third-party-notices.py
	sed -e 's|@PACKAGE@|example|g' -e 's|@PREFIX@|/opt/tcs|g' \
		-e 's|@PROGRAMS@|example|g' packaging/links.sh.in \
		| shellcheck -s sh -
	sed -e 's|@PACKAGE@|example|g' -e 's|@PREFIX@|/opt/tcs|g' \
		-e 's|@PROGRAMS@|example|g' \
		-e 's|^@CHECKS@$$|check_example() { check example runs; }|' \
		packaging/check.sh.in | shellcheck -s sh -
	shellcheck -x -P SCRIPTDIR bin/mk-kernel-dummies \
		bin/rm-kernel-dummies bin/mkgpio bin/mki2c bin/mkiio \
		bin/mkphc bin/mkuinput bin/mkusb bin/mkv4l2 bin/mkvcan \
		bin/rmgpio bin/rmi2c bin/rmiio bin/rmphc bin/rmuinput \
		bin/rmusb bin/rmv4l2 bin/rmvcan tests/kernel-dummies-guard.sh \
		packaging/never-packaged.sh tests/never-packaged.sh
	shellcheck bin/kernel-dummies-guard tests/install-tools-usage.sh
	shellcheck bin/cts-queue bin/cts-queue-clean-build-output \
		bin/cts-queue-copy-references bin/cts-queue-merge \
		tests/cts-queue-clean-build-output.sh \
		tests/cts-queue-copy-references.sh \
		tests/cts-queue-page-conflicts.sh \
		tests/cts-queue-single-lock.sh tests/cts-queue-train-lock.sh \
		tests/cts-queue-train-owner.sh tests/cts-queue-usage.sh \
		tests/cts-queue-via-link.sh tests/cts-queue-quick-format.sh \
		tests/cts-queue-refresh.sh \
		tests/pre-commit-python-layout.sh
	@echo "shellcheck found nothing"
	tests/kernel-dummies-guard.sh
	tests/never-packaged.sh
	tests/install-tools-usage.sh
	tests/cts-queue-clean-build-output.sh
	tests/cts-queue-copy-references.sh
	tests/cts-queue-page-conflicts.sh
	tests/cts-queue-single-lock.sh
	tests/cts-queue-train-lock.sh
	tests/cts-queue-train-owner.sh
	tests/cts-queue-usage.sh
	tests/cts-queue-via-link.sh
	tests/cts-queue-quick-format.sh
	tests/cts-queue-refresh.sh
	tests/pre-commit-python-layout.sh
	python3 -I bin/operational-names --self-test
	@echo "operational-names judges every name it is tested with rightly"
	cd copy-check && cargo fmt --check
	cd copy-check && cargo clippy --all-targets -- -D warnings
	cd copy-check && cargo test
	python3 -I bin/release-set --self-test
	@echo "release-set reads every version requirement it is tested with rightly"
	python3 -I bin/rust-current --self-test
	@echo "rust-current reads rustup rightly"
	$(MAKE) --no-print-directory operational-names

# Hold categories.toml to the files here, as every TCS project does: see
# "Code categories" in README.md. There is no crate or Python package to
# check the names of.
.PHONY: operational-names
operational-names:
	python3 -I bin/operational-names

.PHONY: uninstall
uninstall:
	rm -f $(BINDIR)/tcs-helpers
	rm -rf $(DATADIR)
	@echo "Removed anything installed in $(BINDIR) and $(DATADIR)"
