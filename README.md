# tcs-helpers

tcs-helpers holds the one copy of what the TCS projects -- tcs-xtce,
tcscrc, tcslog, tcslog-tools, tcspecial and tcswebasm -- share for building,
checking and packaging: the make rules and the scripts they run. Each
project used to carry its own copy of these, and the copies drifted apart;
now there is one, and the projects use it from where it is.

It is not installed. A project uses it from a checkout of this repository,
by default the one beside the project, `../tcs-helpers`, so that cloning it
next to the projects is all it takes, and nothing is put in `~/bin`, `/usr`
or `/opt`.

What is here:

| Path | What it is | See |
|---|---|---|
| `bin/tcs-helpers` | Says this checkout's version, and whether it is new enough for a project | [Using it from a project](#using-it-from-a-project) |
| `bin/html-pages` | Keeps each committed HTML page as new as its source | [HTML pages](#html-pages) |
| `bin/rust-current` | Fails where a newer stable Rust is out | [The newest stable Rust](#the-newest-stable-rust) |
| `bin/operational-names` | Holds a project to the naming rule and its `categories.toml` | [Operational names](#operational-names) |
| `bin/release-set` | Holds a project to the versions of the release set | [The release set](#the-release-set) |
| `bin/tcs-copy-check`, `copy-check/` | Finds passages that share eight or more words in a row with a third-party source | [The copy check](#the-copy-check) |
| `bin/cts-queue` | Checks, pushes and merges tcs-xtce branches, one at a time or as a merge train | [The merge queue](#the-merge-queue) |
| `bin/mk-kernel-dummies`, `bin/rm-kernel-dummies` | Make and remove the kernel's dummy devices tests and examples fly tcspecial against | [Kernel dummy devices](#kernel-dummy-devices) |
| `packaging/` | The make rules and scripts for packages and releases | [Using it from a project](#using-it-from-a-project) |
| `githooks/pre-commit` | The hook every project's `make hooks` turns on | [HTML pages](#html-pages) |
| `release-set.toml` | The release set: every deliverable and its version | [The release set](#the-release-set) |
| `categories.toml` | This repository's own code categories | [Code categories](#code-categories) |

Table: What tcs-helpers holds

## Getting it

Clone it beside the TCS projects:

```sh
cd ~/working        # the directory that holds tcs-xtce, tcslog and so on
git clone git@github.com:vomlehn/tcs-helpers.git
```

A project finds it there as `../tcs-helpers`. To keep it somewhere else,
set `TCS_HELPERS` to its path, on the make command line or in the
environment:

```sh
make packages TCS_HELPERS=/path/to/tcs-helpers
```

To check that a project finds it, run its `tcs-helpers` target from the
project's top, which says nothing and succeeds when all is well:

```sh
cd ~/working/tcslog
make tcs-helpers
```

[Troubleshooting](#troubleshooting) gives what it says when something is
wrong, and what to do.

## Using it from a project

The TCS projects already use it. To make a new project use it:

1. Give the project a `categories.toml` and a `rust-toolchain.toml`: see
   [Code categories](#code-categories) and [The newest stable
   Rust](#the-newest-stable-rust).
2. Copy the block below into its Makefile, with its own `PACKAGES`, and
   the `tcs-helpers` target from an existing project's Makefile, such as
   tcslog's, which stops with a message when the checkout is missing or
   too old.
3. Give it what `packaging.mk`'s opening comment asks for, in its own
   `packaging` directory: the Debian control files, the RPM specs and the
   rest. tcslog's is the smallest to copy from.
4. Add `make hooks`, `make operational-names`, `make release-set` and
   `make rust-current` targets as tcslog's Makefile has them, and run them
   from its `make check`.
5. Run `make check` and `make packages`, and read what each says.

A project's packaging -- `make install`, `make uninstall`, `make
install-files`, `make uninstall-files`, `make stage`, `make deb`, `make
rpm`, `make packages`, `make lint-packages`, `make links`, `make
unlinks`, `make check-stage` and `make check-installed` -- runs what it needs from the checkout. All but `make
install-files` and `make uninstall-files`, which copy the project's own
files into place, are the rules in `packaging/packaging.mk`, which the
project's Makefile includes after saying what its packages are:

```make
TCS_HELPERS ?= $(abspath $(CURDIR)/../tcs-helpers)
TCS_HELPERS_REQUIRED := 0.4.0
PACKAGES := tcslog
ifneq ($(wildcard $(TCS_HELPERS)/packaging/install-packages.sh),)
include $(TCS_HELPERS)/packaging/packaging.mk
else
.PHONY: install
install: tcs-helpers
.PHONY: uninstall
uninstall: tcs-helpers
.PHONY: stage
stage: tcs-helpers
.PHONY: deb
deb: tcs-helpers
.PHONY: rpm
rpm: tcs-helpers
.PHONY: packages
packages: tcs-helpers
.PHONY: lint-packages
lint-packages: tcs-helpers
.PHONY: links
links: tcs-helpers
.PHONY: unlinks
unlinks: tcs-helpers
.PHONY: check-stage
check-stage: tcs-helpers
.PHONY: check-installed
check-installed: tcs-helpers
endif
```

The `else` is for a checkout that is missing or older than 0.4.0, the
first with `install-packages.sh`, when there is nothing to include that
has every target: the targets then stop as the project's `tcs-helpers`
target says. The comment at the top of `packaging.mk` lists
what else a project gives it, such as `RPM_DEFINES` for its RPM spec, and
what it must have in its own `packaging` directory.

Before any of them runs, the project checks that the checkout is there and
new enough, and stops with a message saying what to do if not: where to
clone it from, or to update it.

The check is the `tcs-helpers` command, which a project runs from the
checkout:

```sh
../tcs-helpers/bin/tcs-helpers --version         # this checkout's version
../tcs-helpers/bin/tcs-helpers --require 0.4.0   # exit 1 if it is older
```

What the projects use from `packaging/`:

| File | What it does |
|---|---|
| `packaging.mk` | The make rules for `install`, `uninstall`, `stage`, `deb`, `rpm`, `packages`, `lint-packages`, `links`, `unlinks`, `check-stage` and `check-installed`, which a project's Makefile includes |
| `install-packages.sh` | Installs the packages `make packages` built, or removes them, with this system's installer, for `make install` and `make uninstall` |
| `build-deb.sh` | Builds a package's .deb from its stage, for `make deb`, from the control file and maintainer scripts in the project's `packaging/deb/<package>/DEBIAN` |
| `lint-packages.sh` | Runs lintian, rpmlint and shellcheck on what `make packages` built, and `glibc-check.sh`, for `make lint-packages` |
| `glibc-check.sh` | Fails a package any of whose programs or libraries needs a newer glibc than `PACKAGE_GLIBC`, for `make lint-packages` and `make publish-release` |
| `debian-files.sh` | Adds to a .deb the files Debian expects outside `/opt/tcs`: the copyright, `changelog.Debian.gz`, lintian overrides, the ldconfig trigger and `DEBIAN/md5sums`. It is given the project's `packaging/deb` directory, which holds what differs between projects |
| `third-party-notices.py` | Writes `THIRD-PARTY-NOTICES`, the notices a package owes the Rust crates compiled into it: see below |
| `release.sh` | Publishes the packages as a GitHub release, for `make publish-release`: see below |
| `portable/` | The portable build: `Containerfile`, an Ubuntu 22.04 image with what building and packaging every project needs, and `portable.sh`, which builds a project's packages in it, for `make portable-packages`: see below |
| `cite.sh` | Brings a project's `CITATION.cff` to a release, its version and date, and commits and pushes it; `release.sh` runs it once a release is published: see below |
| `attribution/` | The attributions a license asks to be shown where packages are downloaded, which `make publish-release` adds to a release's notes |
| `links.sh.in` | The template of each package's `<package>-links` script, which links its programs into `/usr/local/bin` |
| `check.sh.in` | The template of each package's installation check, `/opt/tcs/libexec/check/<package>`: see [Installation checks](#installation-checks) |
| `make-check.sh` | Makes a package's installation check from `check.sh.in` and the package's fragment of checks |
| `install-tools.sh` | The body of every project's `bin/install-tools`, which `make install-tools` runs: it installs, with apt-get or dnf, what the project's script says it needs, and says what it cannot install |
| `make-releases.sh` | Creates a GitHub release, with its notes from `docs/release-notes`, for each version of a project that has a tag and no release yet; a project's `bin/make-releases` runs it |

Table: The files a project uses from `packaging/`

What differs between projects -- their `make install-files`, Debian
control files and maintainer scripts, RPM specs, `copyright.in`, rpmlint
settings and install hooks -- stays in each project.

## Keeping it up to date

Pull it as you would any other repository:

```sh
cd ~/working/tcs-helpers
git pull
```

The projects use whatever the checkout holds, so a change here reaches them
at their next build. A project that needs a newer version than the
checkout's says so and stops, naming the version it needs.

`VERSION` holds this repository's version, and `CHANGELOG.md` what each
version changed. A change that a project comes to depend on raises the
version, and the project raises the version it requires.

## HTML pages

A project commits each HTML page beside the reStructuredText or Markdown
it is built from, so that it can be read without building it. Two things
keep those pages up to date, both from `bin/html-pages`:

- The pre-commit hook, `githooks/pre-commit`, which also checks the names
  first: see [Operational names](#operational-names). For each `.rst` or
  `.md` file a commit changes whose directory's Makefile has a rule for
  its page, it rebuilds the page and adds it to the commit. It refuses a
  commit whose staged source also has changes that are not staged, since
  the page would be built from text the commit does not hold. A project's
  `make hooks` points git's `core.hooksPath` at this checkout's
  `githooks`, which turns the hook on.
- Before the pages, the hook also runs a project's `python-layout`
  target, where its Makefile has one, with `PYTHON_LAYOUT=--staged`, and
  refuses a commit whose staged Python isn't laid out as the project lays
  out its Python (tcs-xtce's runs its `pyalign --check`). The target
  chooses which files are Python and reads them as staged, so a layout
  fault is found at the commit, not in a merge queue's full check.
- `html-pages check DIR...`, which a project's `make html-check` runs. It
  rebuilds every page in each directory and fails, naming them, where any
  was behind its source, which catches a commit made without the hook.
  The pages it found behind are already rebuilt, and need only
  committing.

A source's page has its name, `NAME.rst` or `NAME.md` making `NAME.html`,
except a directory's README: `README.rst` or `README.md` makes
`index.html`, the page a web server gives for the directory, so that a
project's site has a page at every directory, while the README keeps the
name GitHub shows when the directory is browsed, and Cargo and PyPI read.
Where the directory's Makefile has no rule for `index.html` yet, the
README's page is `README.html`, as it was.

Every page pandoc makes includes `pages/pandoc-head.html` in its head,
with `--include-in-header=$(TCS_HELPERS)/pages/pandoc-head.html`, so
that the projects' pages share one style: table cells
are top-aligned, where pandoc's own styles leave them to the browser,
which centres them. Pages docutils' `rst2html` makes top-align them
already.
`html-pages` sets `TCS_HELPERS` to its own checkout for the rules it
runs, where it isn't set already.

## The newest stable Rust

Every TCS project builds with the newest stable Rust. Each says so in a
`rust-toolchain.toml` at its top:

```toml
[toolchain]
channel = "stable"
```

That names a channel, not a release, so it keeps a build on stable --
not a nightly, not an old release some `rustup override` chose -- without
bringing stable up to date: a stable installed months ago is still
`stable` to rustup. `bin/rust-current` is what notices. Run in a project,
it asks rustup which toolchain a build there would use, fails unless that
is stable, and fails where a newer stable has been released, saying to run
`rustup update stable`. Every project runs it from `make rust-current`,
which its own checks run:

```make
.PHONY: rust-current
rust-current: tcs-helpers
	$(TCS_HELPERS)/bin/rust-current
```

Asking whether a newer stable is out needs the network, so where rustup
cannot ask -- offline, or rustup not there, as in a build that brings its
own Rust -- it warns and passes. A build that must use another release on
purpose says so by name, which outranks the file: `cargo +nightly`, or
`RUSTUP_TOOLCHAIN=1.75` in a job that holds a project to its
`rust-version`.

## Building packages for older systems

A program needs a C library at least as new as the one it was built
against, so packages built on a new system will not install on an older
one. `make portable-packages` builds the project's packages on Ubuntu
22.04, whose glibc is 2.35, in a Podman container, so that they install
on Ubuntu 22.04 and later, Debian 12 and a current Fedora:

```sh
make portable-packages             # build/packages, as make packages
make lint-packages                 # glibc 2.35 at most, among the checks
PORTABLE_REBUILD=1 make portable-packages   # the image made again
```

`make lint-packages` and `make publish-release` read every ELF file in
the packages, with `glibc-check.sh`, for the glibc versions it needs, and
fail on any newer than `PACKAGE_GLIBC`, 2.35 unless a project says
otherwise. That catches packages built on this system with `make
packages`, and a portable build that took a file Cargo built on the host,
as happens when a Makefile ignores `CARGO_TARGET_DIR`: either installs
here and fails on an older system. `PACKAGE_GLIBC` moves with the
Containerfile's `FROM` line.

The image, `tcs-portable-build`, is built from
`packaging/portable/Containerfile` the first time, and again whenever the
Containerfile changes, the image being labelled with its checksum;
`PORTABLE_REBUILD=1` builds it again too, with the newest Rust and
Ubuntu's updates. It has rustfmt, which tcs-xtce's generator formats its
code with, and maturin, which builds the wheels tcs-xtce's packages
install. The directory holding the project, and so the checkouts beside
it, is mounted at the same path, and the build runs as whoever runs it.
Cargo builds into `target/portable`, apart from the host's `target`, and
keeps its downloads between builds in the volume `tcs-portable-cargo`. The
`.deb` files are compressed with xz, which every dpkg reads, rather than
zstd, which older ones do not.

## What `make install` does in a project

`make install` builds the project's packages, the .deb and the RPM, as
whoever ran make, with `make packages`; then it installs those of the
kind this system takes, with its usual installer, which also installs
what they depend on:

| System, by `/etc/os-release`'s `ID` or `ID_LIKE` | Installs | With |
|---|---|---|
| `debian`, `ubuntu` | the .debs | `apt-get install ./<file>.deb` |
| `fedora`, `rhel`, `centos`, `rocky`, `almalinux` | the RPMs | `dnf install ./<file>.rpm`, or `yum` without dnf |
| `suse`, `opensuse`, `sles` | the RPMs | `zypper install ./<file>.rpm` |

Table: What `make install` installs, by system

The system is told by `/etc/os-release` rather than by which tools are
present, since a Debian system may have `rpm` installed too. The files
are named exactly, at the project's version and `DEB_REVISION`, which is
the RPM's release as well, so that nothing stale in `build/packages` is
installed. `make uninstall` removes the project's packages with the same
installer (`apt-get remove`, `dnf remove`, `zypper remove`); the
packages' own removal scripts take away any links `make links` made.

Only the installer runs privileged, under `SUDO`, which is `sudo`, and
empty when make runs as root. These, on the command line or in the
environment, change what happens:

| Variable | What it does |
|---|---|
| `DRY_RUN=1` | Runs the installer's own no-change mode -- `apt-get -s`, `dnf` or `yum --assumeno`, `zypper --dry-run`, `rpm --test` -- without `SUDO`, to show what install or uninstall would do |
| `PACKAGE_FORMAT=deb` or `rpm` | Installs that kind whatever the system is: with its usual installer where it has one, and otherwise with the first of `dnf`, `yum` and `zypper` present |
| `INSTALLER=<command>` | Runs that installer: `apt-get`, `apt`, `dpkg`, `dnf`, `yum`, `zypper` or `rpm`, or a path to one; the kind is the one it installs |
| `SUDO=<command>` | Runs the installer under that instead of `sudo`; `SUDO=` runs it as yourself |

Table: The variables that change what `make install` does

```sh
make install DRY_RUN=1                      # see what it would do
make install                                # do it
PACKAGE_FORMAT=rpm make install DRY_RUN=1   # the RPM, on any system
make uninstall
```

On a system it does not know, `make install` stops, naming the `ID` and
`ID_LIKE` it read and saying to give `PACKAGE_FORMAT` and, if need be,
`INSTALLER`. If the kind the system takes was not built, because
`dpkg-deb` or `rpmbuild` is missing, it stops and says which to install;
`make deb` and `make rpm` themselves say so in a line and carry on, so
that `make packages` builds what it can.

`make install-files` is what `make install` was before 0.4.0: the
project's own copy of its files into `$(DESTDIR)$(PREFIX)`, which `make
stage` uses, as `STAGE_TARGET`, to make the tree the packages are cut
from, and which a developer can use to install without a package. `make
uninstall-files` removes that copy. `make install` and `make uninstall`
take no `DESTDIR` or `PREFIX`, the packages going under `/opt/tcs`, and
stop, naming `install-files`, if given either.

## Installation checks

Every package with programs installs a small, fast script that tests
them, `/opt/tcs/libexec/check/<package>`, which anyone can run after
installing it, with no root, network or display:

```sh
/opt/tcs/libexec/check/tcs-xtce        # after installing tcs-xtce
make check-installed                   # every package of a project
make check-stage                       # the same, on the staged files
```

It is kept out of `/opt/tcs/bin`, which is on every login's `PATH`,
since nobody needs it there. Each check prints one line, `ok: <program>
<what>` or `FAIL: <program> <what>: <why>` followed by the program's
last lines of output, and the script ends with a summary. Every check
runs, whatever failed before it, so that one run shows every failure;
one that takes over 10 seconds is stopped and failed. The script exits 0
if every check passed, 1 if any failed, and 2 for a usage mistake or a
program that is not installed. `--prefix DIR` checks the programs in
`DIR/bin` instead, which is how `make check-stage` checks the stages.
The checks run in a temporary directory, which is also their `HOME` and
every XDG directory, with `DISPLAY` and `WAYLAND_DISPLAY` unset, and the
directory is removed at the end.

A project makes the script in its `install-files` with `MAKE_CHECK`,
from `check.sh.in` and a fragment of its own:

```make
$(MAKE_CHECK) tcs-xtce $(PREFIX) "tcs-xtce xtce-digest tcs-xtcee" \
	packaging/check/tcs-xtce.sh \
	$(DESTDIR)$(PREFIX)/libexec/check/tcs-xtce
```

The fragment defines a function for each program, `check_<program>`
with any `-` made `_`, and `make-check.sh` refuses a fragment that
leaves one out. The functions call these, each running the installed
program with the arguments given, in the checks' own directory:

| Function | Passes when |
|---|---|
| `check PROGRAM WHAT ARG...` | the program exits 0 |
| `check_output PROGRAM WHAT TEXT ARG...` | it exits 0 and writes `TEXT` |
| `check_refusal PROGRAM WHAT TEXT ARG...` | it exits non-zero and writes `TEXT` |
| `check_file PROGRAM WHAT FILE` | `FILE`, which a check made it write, is there and not empty |

Table: The checks a fragment calls

A check the table has no function for calls `pass PROGRAM WHAT` or
`fail PROGRAM WHAT WHY` itself. A fragment writes the inputs its checks
need into `$files`, a directory of the checks' own, with here-documents. `make check-stage` fails a
package that installs programs in `bin` without a check, and `make
lint-packages` runs shellcheck on every check it finds in the stages.

## Third-party notices

Nearly every Rust crate's license -- MIT, Apache-2.0, the BSD licenses,
Zlib, Unicode-3.0, the SIL Open Font License of a font a crate embeds --
requires its copyright and license notices to go with every copy, and a
program is a copy of the crates compiled into it. So each package of
compiled code carries `THIRD-PARTY-NOTICES` in its documentation
directory, which a project's `install-files` writes with
`third-party-notices.py`, as `packaging.mk`'s `THIRD_PARTY_NOTICES`:

```make
$(THIRD_PARTY_NOTICES) . $(DESTDIR)$(DOCDIR)/tcslog/THIRD-PARTY-NOTICES \
	tcslog tcslog-c
```

It is given the Cargo workspace, the file to write, the package's name and
the workspace's crates the package ships, or none for all of them. It
lists every crate those are built from for the host, without the ones they
are only tested or built with and without procedural macros, as `cargo
tree` resolves them with the build's features, and the Rust standard
library, whose notices come from the toolchain. Each crate is given with
its license; where it offers a choice, the one taken, which is the first
in the script's `PREFERRED` list; and every license and notice file it
ships, their texts following the list, each printed once. A crate that
ships none gets the standard text of its license from `packaging/licenses`
or `LICENSE-APACHE`, with its authors as the copyright holders.

A package built in more than one workspace -- a library in one, a Python
extension module in another -- names each of the others after `--also`,
with its crates, and gets one file listing every crate once:

```make
$(THIRD_PARTY_NOTICES) rust $(RT_DOCDIR)/THIRD-PARTY-NOTICES tcsxtce \
	tcsxtce-c --also rust/tcsxtce-python
```

A crate of any of the workspaces is the package's own and isn't listed,
even where another of them takes it as a path dependency.

The standard library's notices, the toolchain's `COPYRIGHT-library.html`,
quote the license and notice files of every crate the library is built
from: over two hundred and fifty, most of them the same few texts. Each
is numbered with the crates' own texts, so that it too is printed once,
and the notices say `Text [n]` where they quoted it. That takes a
package's `THIRD-PARTY-NOTICES` from about 1.5 MB to about 250 KB, every
text still in it.

Slint is offered under GPL-3.0, its royalty-free license for desktop
applications and a commercial one; the projects take the royalty-free
one, which they meet with Slint's attribution badge in their READMEs.

cargo runs offline, so the workspace must have been built, as
`install-files` has done by then.

## Publishing a release

`make publish-release` builds the project's packages and publishes them as a
GitHub release, with `gh`:

```sh
git tag v1.2.0 && git push origin v1.2.0
make publish-release RELEASE_NOTES=notes.md
make publish-release RELEASE_TAG=rc10 RELEASE_NOTES=notes.md \
	RELEASE_FLAGS=--prerelease
```

The notes are the project's, written for the release. After them come
the attributions the project names in `RELEASE_ATTRIBUTION`, each from
`packaging/attribution/<name>.md`: a license of something compiled into
the packages may ask to be credited where the packages are downloaded,
as Slint's royalty-free license does, and the project says so once
rather than each release remembering it:

```make
RELEASE_ATTRIBUTION := slint
```

A release's packages are built with `make portable-packages`, so that
they install on older systems; `RELEASE_BUILD=packages` builds them on
this system instead.

Nothing is published if the tag is not on GitHub, the tag has a release
already, or a package has no `THIRD-PARTY-NOTICES`. A release that
exists is left alone; replace its files with `gh release upload
--clobber`.

Once the release is published, `cite.sh` brings the project's
`CITATION.cff`, where it has one, to it, so that GitHub's "Cite this
repository" names the latest release: `version:` becomes the tag's
version, without its `v`, and `date-released:` today's date in UTC. The
file is committed alone, on the branch checked out, and pushed. A
prerelease, or a tag that is not `v` and a version, leaves it alone, and
so does a project without one. Nothing is published while the file has
changes that are not committed, since publishing commits it. To bring
it to a release by hand, run `packaging/cite.sh v1.2.0` from the top of
the project.

The tag's own copy of the file is the one committed before the tag, and
so cites the release before; the branch's copy, which GitHub shows,
cites the new one.

## Code categories

TCS code is in six categories. This is the one statement of them, which
every TCS project's documents, `categories.toml` and `make ntss` use:

| Category | What it is | Such as |
|---|---|---|
| Operational code | Code a mission depends on while it operates: vehicle code, aboard the vehicle, and MOC code, in the mission operations centre | tcspecial, tcsmoc, tcsprotocol, tcslog, tcsxtce, tcsccsds |
| Software tools | What makes or checks what operational code is built from or loads: generators, editors, checkers | the tcs-xtce compiler, tcs-cfge, tcs-xtcee, tcs-verify, tcs-diagram, tcs-ui |
| Verification tools | What is used only to test: stand-ins for the world and the MOC, test programs and fixtures | tcs-sim, tcs-moc, tcspecial's test apps, `tests/` |
| Infrastructure | What builds, packages, documents and checks the code | tcs-helpers, `install-tools`, makefiles, CI, `make ntss` |
| Analysis tools | What works on what a mission produced | tcslog-tools |
| Examples | What is there to show how the rest is used | each project's `examples/` |

Table: The code categories

The names follow DO-178C where they can: its "software tools" are every
tool, verification tools among them, but here software tools are the
others. Software tools take the most care of all but operational code,
since a mistake in what they make or pass reaches a vehicle with no fault
in the operational code.

Each project says which category each of its directories is in, in a
`categories.toml` at its top, with a key of its `[categories]` table for
each category it has:

```toml
[categories]
operational = ["tcspecial", "tcsprotocol", "python/tcsmoc"]
software-tools = ["tcs-cfge", "python/tcs_ui"]
verification-tools = ["tcs-sim", "tests"]
infrastructure = ["packaging", "bin", "docs"]
examples = ["examples"]
```

A directory stands for everything under it but what a deeper path covers; a
path can name a file, or hold a `*` to stand for several, as
`cpp/include/tcsxtce-*` does where one directory holds headers of two
categories. A file at the top, in no directory, is infrastructure.
`bin/operational-names` holds the file to the project, as below.

## Operational names

A name says whether code is operational: find the prefix, `tcslog` if
the name starts with it and `tcs` otherwise. A letter after it, or
nothing, is operational (`tcspecial`, `tcsmoc`, `tcslog`, `tcslogc`,
`tcsxtce`); a hyphen or an underscore is not (`tcs-cfge`, `tcs-verify`,
`tcs_xtce`, `tcslog-tools`). The rule covers published names, libraries,
executables and header files, and not projects or the packages they
install with. tcspecial's design, "Operational code and its names", gives
the requirements.

Operational code is built only from operational code, and
`bin/operational-names` holds a project to that. It is the one statement
of the rule, and every project runs it from `make operational-names`,
which its `make check` runs:

```sh
$(TCS_HELPERS)/bin/operational-names \
	--pyproject python/pyproject.toml \
	--install tcspecial --install tcs-moc \
	--desk-feature tcspecial/visual=tcs-diagram \
	--except 'tcs-xtce=why, until it can go'
```

It fails where an operational crate of the project's Cargo manifests
(`--manifest`, or `./Cargo.toml`) is built from a crate with a
non-operational name, or where an operational Python package of a
`--pyproject` imports one. `--install` names the crates a project builds
together for installing, which cargo builds with their features pooled;
they are checked as so built, and a `--desk-feature` found on in that
build -- tcspecial's visual window, which never flies -- is a warning, as is
each name given with `--except`, every run, until it is gone.

It holds the project's `categories.toml` (`--categories`, or
`./categories.toml`) to the project too. It fails where a file git tracks
is in a directory no path covers, where a path covers nothing git tracks,
and where a crate or Python package has an operational name and is not in
an operational directory, or is in one and has another name.

The pre-commit hook runs `make operational-names` too, when a commit
changes a Cargo manifest or lock file, a `pyproject.toml`, Python or
`categories.toml`, or adds a file, so that a dependency on a tool, or a
directory in no category, is refused when it is committed.

## The release set

The TCS deliverables are released as a set: every crate published on
crates.io and every Python distribution, each at the version released
with the others and tested with them. `release-set.toml` names the set
and each version in it, and is the one statement of it. The Python
distributions are out of the set for now, none being on PyPI until the
Rust and C/C++ code under them is settled; they come back, as its
`[python]` table, when they are to be published.

A project's own pins only make it consistent with itself: tcspecial built
and passed every test on tcslog 0.3.1 and tcsxtce 0.7.0 long after tcslog
0.7.0 and tcsxtce 0.8.0 were made, because nothing it ran asked whether
those were the versions being released. `bin/release-set` asks. Every
project runs it from `make release-set`, which its `make check` runs:

```sh
$(TCS_HELPERS)/bin/release-set \
	--except 'tcsos=why, until it can go'
```

It reads every Cargo manifest, `Cargo.lock` and `pyproject.toml` git
tracks in the project, its submodules' too, and fails where:

1. a manifest whose package is in the set gives another version than the
   set's, or a `pyproject.toml` whose distribution is;
2. a dependency on a deliverable -- normal, dev, build, for a target, in
   `[workspace.dependencies]` or in `[patch]` -- asks for a version the
   set's does not meet;
3. a dependency on a deliverable is taken from a checkout of another
   project, by a path outside this one, rather than from crates.io (a path
   inside the project, to one of its own crates, is how a project builds
   itself);
4. a `Cargo.lock` holds a deliverable at any version but the set's;
5. a Python dependency on a deliverable is not met by the set's version.

Each failure names the file and line, and what to change. A name given
with `--except` is warned of instead, with why, every run, until it can
go.

### Testing the set before it is published

A project tests against what is on crates.io, so a change in one project
that breaks another is found only once the first is published, when the
version it took can never be used again. `release-set --cargo-home DIR`
writes a cargo home, in DIR, in which every crate of the set that a
checkout beside the project holds is patched to that checkout:

```sh
$(TCS_HELPERS)/bin/release-set --cargo-home target/whole-set \
	-- cargo test --workspace
```

The command after `--` runs from the project's top with that cargo home,
and every `Cargo.lock` git tracks is put back as it was afterwards,
however the command ends: a build with crates patched to checkouts
rewrites the lock to take them from there, and a lock committed so builds
from nothing anyone else has. Run builds through it, not with
`CARGO_HOME` set by hand.

It is a cargo home rather than a `--config` file so that the builds the
tests start themselves read it too. The registry and git checkouts are
linked to the user's own, so nothing is fetched again, and the user's
`config.toml` is carried over. It fails where a checkout holds a crate of
the set at another version than the set's, saying which. A git worktree
is not taken for its checkout. A project gives it as `make whole-set`,
which its `make test-all` runs.

### Naming and tagging the set

A set is named for the day it is released: the four-digit year, the
two-digit month and the two-digit day, with dots between,
`2026.12.08`. A second set the same day adds a hyphen and a two-digit
sequence number, `2026.12.08-01`. The name is `release-set.toml`'s
`[set] name`, which `bin/release-set` refuses in any other form, and the
set is tagged with it, with no prefix, here in tcs-helpers, on the
commit that gives it, once every crate in it is published:

```sh
git tag -a 2026.12.08 -m "Release set 2026.12.08"
git push origin 2026.12.08
```

### Moving the set

To move the set, change `release-set.toml` first, then each project until
`make release-set` passes in all of them; run `make whole-set` in each
against the others' checkouts; then run the full test pass on the set,
and publish it. The pre-commit hook runs `make release-set` when
a commit changes a Cargo manifest or lock file or a `pyproject.toml`.

## The copy check

The TCS projects say things in their own words, never in a third-party
source's, nor in a close derivation of a source's words: that is the
user's copyright rule. `bin/tcs-copy-check` holds a project's files to
it. It reports each passage of prose that shares eight or more words in
a row with one of these sources, all in tcs-xtce's `references`
directory, which its Makefile fetches (`make -C references all editor`):

| File | What it is |
|---|---|
| `xtce-1.1.xsd`, `xtce-1.2.xsd`, `xtce-1.3.xsd` | The XTCE schemas; their annotations are the source |
| `xml.xsd` | W3C's schema of the `xml:` attributes, which the XTCE schemas import; its annotations are the source |
| `XTCE-1.1.pdf`, `XTCE-1.2.pdf`, `XTCE-1.3.pdf` | The XTCE specifications |
| `CCSDS-133x0b2e2.pdf` | CCSDS 133.0-B-2, the Space Packet Protocol |
| `CCSDS-660x0b2.pdf` | CCSDS 660.0-B-2, CCSDS's adoption of XTCE 1.2 |
| `CCSDS-660x1g2.pdf` | CCSDS 660.1-G-2, the XTCE Green Book |

Table: The sources the copy check reads

`SpaceSystem.xsd` and `XTCE.pdf` there are copies of the 1.3 files, and
are not read. A missing source stops the check with a message naming it:
a check against fewer sources could pass a copy.

The PDFs are turned into text by `pdftotext`, from poppler-utils, run as
a program of its own. The texts are cached in `copy-check/cache`, which
git ignores, under names holding each PDF's SHA-256, so a PDF that
changes is read again.

### What is compared

Words are runs of letters and digits, lower-cased, so punctuation, case
and line breaks don't hide a copy. Eight words is the user's choice:
long enough that the common phrases any two texts on one subject share
don't trip it, and short enough to catch a sentence copied, or copied
with a word or two changed. A section number of three or more parts
joined by dots, such as 4.3.2.2.5.2, is one word, in the sources and in
the text checked alike, so that the numbers a citation gives don't make
a run with the words around them.

A run made only of names the XTCE schemas define (the `name` of each
element, attribute, type and group, and each enumeration's `value`,
compared word by word) is not reported: such names are facts, which any
text about XTCE uses. A list of the alarm levels, `normal`, `watch`,
`warning`, `distress`, `critical`, `severe`, passes; with a word such as
"and" in it, the run is no longer all names, and is reported where it
is eight words or more.

The names of the standards bodies the sources come from are facts too:
CCSDS, the Consultative Committee for Space Data Systems; OMG, the
Object Management Group; and W3C, the World Wide Web Consortium, each
in full or by its initials, case ignored. Their words are left out of
the comparison as a fair quotation's are (below), so "the Consultative
Committee for Space Data Systems (CCSDS)" passes. The list, the crate's
`STANDARDS_BODIES`, holds names only, never passages.

A run never crosses from one comment to the next: in code, the end of a
comment block (a run of comment lines) ends a run, so comments
separated by code are each checked alone.

XML markup and addresses are taken out of the sources and of the text
checked alike, since they are names and syntax that every text about
XTCE shares: a tag, XML comment or declaration (`<` and a letter, `/`,
`?` or `!`, up to the next `>`), and an address (a URI such as
`https://...`, a `www.` name, or a `urn:`).

### Which files are read, and which part

Only prose is read: whole documents, and the comments of code. The
check knows a file's kind by its name; a template ending in `.in` by its
name without it; and a file with no extension by its `#!` line.

| Kind | Files | What is read |
|---|---|---|
| Documents | `.rst`, `.md`, `.txt`, `README` | All of it |
| C, C++, Java, Slint | `.c`, `.cc`, `.cpp`, `.cxx`, `.h`, `.hh`, `.hpp`, `.java`, `.slint` | `//` and `/* */` comments; not strings, characters or C++ raw strings |
| CSS | `.css` | `/* */` comments |
| JavaScript | `.js`, `.mjs` | As C, and not template strings |
| Rust | `.rs` | `//` and nested `/* */` comments, doc comments among them; not strings, raw strings or characters |
| Python | `.py`, `.pyi`, `#!` python | `#` comments and docstrings (a string that starts its line after a line ending in `:`, or before any code); not other strings |
| Shell, RPM specs, container files | `.sh`, `.bash`, `.spec`, `Containerfile`, `Dockerfile`, `#!` sh, bash, dash, ksh, zsh, a first line `# shellcheck shell=` sh, bash, dash or ksh | `#` comments where a word starts; not quoted strings or here-documents |
| Makefiles | `Makefile`, `GNUmakefile`, `makefile`, `.mk` | `#` comments, not escaped `\#`; a recipe line is read as shell |
| TOML | `.toml` | `#` comments; not strings |
| YAML | `.yaml`, `.yml`, `.ytcs`, `.cff` | `#` comments after white space; not quoted or block scalars |
| Ruby | `.rb`, `#!` ruby | `#` comments and `=begin` blocks |
| expectb, CMake | `.expectb`, `CMakeLists.txt` | `#` comments; not strings |

Table: The kinds of file the copy check reads

Every other file is not read: XML documents (XTCE, `.xtcs`, schemas,
SVG, HTML), whose words are names and values; data, such as JSON and
expected test output; and files that aren't UTF-8 text. The check ends
by saying how many files it read the prose of, and how many it didn't,
by extension.

Generated files are not read either, since their reference is what they
were made from. A file is generated where `@generated` is in its first
five lines (the marker generated code carries, searched as far as
rustfmt's `format_generated_files` searches), or where a directory above
it holds `objects.inv`, which Sphinx writes into every HTML build, so a
committed Sphinx build is left out whole.

Wherever the files come from, the check also leaves out license texts
(`LICENSE` and `LICENSE-*`) and anything in a directory named `.git`,
`target` (Cargo's build output), `cfs` or `fprime` (vendored cFS and F´,
which are never edited).

### Quotations and titles

A quotation that is itself the point, as a review quotes the text it
reviews, may stay, briefly and attributed. A passage is not reported
where its words are in a quotation that is:

1. in quotation marks: a straight `"` opens it and the next `"` closes
   it, or a curly `“` opens it and `”` closes it, within one paragraph;
   a mark in inline code, between one or two backticks (reStructuredText's
   ``` ``literal`` ``` or Markdown's `` `code` ``), is code, not a
   quotation mark;
2. cited: its paragraph or its section, outside its quotations, names a
   source (XTCE, CCSDS, a CCSDS book's number such as 660.1-G-2, the
   Green Book, the Element Description, `xml.xsd` or W3C) and a place in
   it (a section, as "section 3.3", "§3.3" or a number of three or more
   parts such as 3.3.1; a page, as "p. 3-2", "pp. 4" or "page 12"; a
   line, as "line 687"; a table, a figure or an annex);
3. at most 40 words long, the user's choice.

A paragraph is a run of lines that aren't blank, so a blank line, or a
line of code between two comments, ends one; in a document, a list item
that follows an item at the same indentation starts a new one. A
section is, in a document, the text from a heading (reStructuredText's
underlined or overlined title, or Markdown's `#` line) to the next
heading of the same or a higher level; in code, a comment block, a run
of comment lines. So a list of sources under a heading such as
"Locations", each item naming its document and page, cites every
quotation in its items, and a comment that names its source once cites
every quotation in it.

The quotation's words are left out of the comparison, and the text
before and after it is each checked alone, never as one run across it.
A passage in a quotation that is not cited, or in a cited one over 40
words, is reported, and the report says which.

For example, this, from tcs-xtce's manual, passes, since its paragraph
names a source, CCSDS 660.1-G-2, and a section in it:

```rst
``bitOrder`` says "whether the Most Significant Bit (MSB) or Least
Significant Bit (LSB) is the first bit in the stream" of each group
(CCSDS 660.1-G-2, 4.3.2.2.5.2).
```

A title passes too, whatever its length and without a place cited,
where it is marked as one: in quotation marks, or in italics
(reStructuredText's `*...*`, Markdown's `*...*` or `_..._`). A span
marked so is a title where every word of four or more letters in it
starts with a capital letter or a digit, or is a name the XTCE schemas
define, and no sentence ends in it. A title is left out of the
comparison as a quotation is. This passes, where the same words
unmarked are a run of eight words in the Space Packet Protocol's own
text:

```rst
CCSDS 133.0-B-2, *Space Packet Protocol*
```

There is no other way to let a passage through: no list of passages or
files allowed.

### Running it

`bin/tcs-copy-check` builds the program with Cargo where it is out of
date, and runs it from this checkout. It checks one of:

- `--tracked`: every regular file git tracks in the current directory
  and below;
- `--staged`: every regular file staged for the next commit, as staged;
- the files named, and the files in the directories named, walked
  without following symbolic links.

Each passage found is written as `file:line:`, then how many words it
shares, the source and the words themselves; the program then says what
to do: rewrite each passage in your own words from the facts it states,
since changing a few words leaves it derived from the source. It exits 0
where nothing is found, 1 where something is, and 2 where the check
couldn't be made.

A project uses it through a `copy-check` target in its Makefile, which
the pre-commit hook runs with `COPY_CHECK=--staged`, and which `make
check` runs too:

```make
# How copy-check chooses its files: --tracked for every file git tracks;
# the pre-commit hook gives --staged.
COPY_CHECK ?= --tracked

.PHONY: copy-check
copy-check:
	"$(TCS_HELPERS)/bin/tcs-copy-check" \
		--references "$(TCS_XTCE)/references" $(COPY_CHECK)
```

The library under it, `copy-check/src/lib.rs`, is the check itself, for
Rust programs that check text of their own: the conformance suite's
guard of its test purposes uses it through a path dependency on this
checkout.

## The merge queue

`bin/cts-queue` checks, pushes and merges tcs-xtce branches with no one
watching. It runs the full check tcs-xtce's CI runs, on this machine,
and merges only what passed it against the newest `main`. Each branch
is a worktree of a tcs-xtce checkout, and is named to it as an item:

- `PR:WORKTREE` for a branch with an open pull request, such as
  `312:assign-element`;
- `-:WORKTREE` for a branch with none yet, whose pull request it opens
  from the branch's commits.

`WORKTREE` is the part of the worktree's directory name after
`tcs-xtce-`: `assign-element` is `tcs-xtce-assign-element`.

```sh
bin/cts-queue [--no-merge | --batch [--no-wait]] SLOT ITEM...
```

With no option, it takes the items one at a time. For each, it refuses a
worktree with uncommitted changes, or on a branch other than its pull
request's; merges `origin/main` into it, keeping the branch's side of
any generated page that conflicts and stopping on any other conflict,
then builds the pages again in a commit of their own (see "Generated
pages" below); brings everything generated up to date with the
project's `make refresh` (`make generate python c-runtime` where it has
no such target), so that no check reads code generated before the merge;
runs a few quick checks (line width, documentation headers,
cross-references, the demo mission's readings) and, if they pass, the
full check, about 40 minutes; pushes the branch; opens its pull request if it has none; and
merges it, if `main` has not moved since the check began. A merged
item's worktree, build output and branch are removed, but a worktree
holding untracked files is kept. An item that fails is reported, and the
queue goes on to the next.
`--no-merge` does everything but the merge.

`--batch` runs the items as a merge train, the way bors and GitLab's
merge trains do: it merges every item into one integration branch made
from `origin/main`, in the worktree `tcs-xtce-train`, runs one full
check on it, and, if that passes, pushes the integration branch to
`main` as a fast-forward. `main` then holds exactly the tree that was
checked, and GitHub marks each item's pull request merged. One check
serves every item, where taking them one at a time needs a check of
each against the `main` the last merge made. If the check fails, the
items the failures point to are checked apart from the rest, each
alone: a branch that adds or changes a failing test, changes a file
where a test panicked or a file the log names as failing, or fails a
quick check the log shows failing. Where nothing points to an item, the
items are split in half and each half is run as a train of its own, and
so on, so that the failing branch is found by bisection and the rest
merge. An item that conflicts with the others is left out of the train
and reported. After the last merge, the pages are built again once, in a
commit of their own, before the check.

Generated pages are the files a project's `.gitattributes` marks with
the attribute `linguist-generated`, which GitHub's Linguist library
defines for generated files and GitHub uses to collapse their diffs in a
pull request ([Linguist's
overrides](https://github.com/github-linguist/linguist/blob/main/docs/overrides.md)).
Two branches that each change a page's source both change the page, and
their merge conflicts in it with nothing a person needs to decide: the
page is made again from the merged source. So a merge whose conflicts
are all in generated pages keeps the branch's side of each, and once
the merges are done, every generated page git tracks is removed and
built again with `make html`, and those that changed are committed
together, "Rebuild the generated HTML pages after merging". This also
brings up to date a page that merged without a conflict but from two
sources. A conflict in any other file, an `.html` file written by hand
included, stops the merge for a person, as do a page build that fails, a
page `make html` does not build, and a build that changes a tracked file
that isn't a generated page.

A slot, `SLOT`, is the name of a lock file under the queue directory's
`slots/`, such as `slot1`: one full check runs in each slot at a time,
and a run waits in `flock`, without polling, until its slot is free.
Two runs in two slots check two things at once. Train runs all use the
one integration worktree, so they also take `slots/train.lock`, and run
one after another whatever their slots; with `--no-wait`, a train run
that finds another under way is refused at once, with exit status 1,
rather than waiting for it.

Only `cts-queue` should merge to tcs-xtce's `main` while it runs: an
item or train whose check began before `main` moved is not merged, but
reported to be queued again, since its check no longer stands for what
the merge would make.

Two environment variables say where things are:

| Variable | What it names | Unless set |
|---|---|---|
| `CTS_QUEUE_DIR` | The queue directory: `results.txt`, `logs/` and `slots/` | `$HOME/working/cts-queue` |
| `CTS_WORK_DIR` | The directory holding the checkouts: `tcs-xtce`, its worktrees `tcs-xtce-WORKTREE` and `tcs-xtce-train`, and `tcs-helpers`, which each check uses as its `TCS_HELPERS` | `$HOME/working` |

Table: Where cts-queue looks

Each thing the queue does is a line, with the date and time, in
`results.txt`, which is also written on standard error: a check begun,
a pull request opened, an item merged, a check failed, and why. The
output of each item's check is in `logs/WORKTREE.log`, and of each
train's in `logs/train-NAME.log`. `NAME` is the hour and minute the
train began, such as `1730`, and each later round adds to its train's
name: `a` and `b` for the two halves, `r` for the items no failure
pointed to and `s1`, `s2` and so on for each suspect, as in `1730ab`.
The queue
directory is the queue's own, outside this checkout, and nothing in it
is committed.

Each check builds from a clean `target/`, through `sccache` where
`~/.cargo/bin/sccache` is installed, so that what an earlier check
compiled is not compiled again. Three helpers, found beside
`bin/cts-queue`, do one thing each for it:

| Script | What it does |
|---|---|
| `bin/cts-queue-clean-build-output DIR` | Removes every `target` directory under `DIR`, and every link named `target`, after a check, so that each slot keeps only one build on disk |
| `bin/cts-queue-copy-references SRC DEST` | Copies the fetched files in tcs-xtce's `references` (schemas and specifications, which git does not track) into a train's worktree, leaving the files git tracks there as they are |
| `bin/cts-queue-merge merge LOG REF [MESSAGE]`, `bin/cts-queue-merge pages LOG` | Merges a branch, leaving conflicts in generated pages to be built again, and builds the pages again in a commit of their own: see "Generated pages" above |

Table: The helpers of cts-queue

`cts-queue` needs bash, git, `gh` signed in to GitHub, and `flock`, from
util-linux. The tcs-xtce checkout's `origin` must be on GitHub: the
merge commits of a train name each pull request as GitHub does, "Merge
pull request #N from OWNER/BRANCH", with the owner read from `origin`'s
URL, and a train whose `origin` is elsewhere is refused before any item
is pushed.

## Kernel dummy devices

A dummy device is one the kernel makes under a real device's name, with
no hardware behind it: a virtual CAN bus (`vcan`), a GPIO chip
(`gpio-sim`), an I2C bus (`i2c-stub`), an IIO sensor (`iio_dummy`), a
PTP hardware clock (a `netdevsim` device's, which `ptp_mock` keeps), a
camera (`vivid`), a USB bus (`dummy_hcd`, with `raw_gadget` to play a
device on it), and the uinput device tcs-sim makes input devices
through. tcspecial's tests and examples fly it against them. The
scripts that make and remove them are here:

| Script | What it does |
|---|---|
| `bin/mk-kernel-dummies [kinds]` | Makes the dummy devices named -- `can`, `gpio`, `i2c`, `iio`, `phc`, `uinput`, `usb`, `v4l2`, or `all` that this kernel can make -- and gives them to the user who ran it; with none named, `can gpio i2c uinput` |
| `bin/rm-kernel-dummies [kinds]` | Removes what `mk-kernel-dummies` made |
| `bin/mkvcan`, `bin/mkgpio`, `bin/mki2c`, `bin/mkiio`, `bin/mkphc`, `bin/mkuinput`, `bin/mkusb`, `bin/mkv4l2` and an `rm` for each | Make or remove one kind, which the two above run |
| `bin/kernel-dummies-guard` | The checks every one of them makes first, sourced by each |

Table: The scripts for the kernel's dummy devices

They load kernel modules and make devices as root, so:

1. **They are never installed**, by a project's `make install` or in any
   package: they are run from this checkout only.
   `packaging/never-packaged.sh`, which `lint-packages.sh` runs, refuses a
   package that holds any of them.
2. **They are their owner's alone.** Each refuses to run while any file of
   the set can be read, written or run by anyone but its owner, which a
   checkout leaves them, and says what to run:

   ```sh
   cd bin && chmod go= mk-kernel-dummies rm-kernel-dummies \
       kernel-dummies-guard mkgpio mki2c mkiio mkphc mkuinput mkusb \
       mkv4l2 mkvcan phc-rule rmgpio rmi2c rmiio rmphc rmuinput rmusb \
       rmv4l2 rmvcan uinput-rule usb-rule v4l2-rule
   ```

3. **They run in a virtual machine.** Tests make their dummy devices in a
   throwaway virtual machine, where root is that machine's own:
   tcspecial's `make kernel-dummies-test` does. On a machine that is not
   a virtual machine they refuse, unless `--on-this-host` comes first,
   for an example flown on a desk:

   ```sh
   sudo bin/mk-kernel-dummies --on-this-host gpio
   sudo bin/rm-kernel-dummies --on-this-host gpio
   ```

   Nothing made survives a reboot.

## Troubleshooting

Each message below is what a tool says, word for word but for the paths
and versions, followed by what to do.

**When a project starts a build**

- `No tcs-helpers checkout at /path: clone https://github.com/vomlehn/tcs-helpers beside this repository, or set TCS_HELPERS to where it is.`

  The project looked for the checkout beside it and found none. Clone it
  as [Getting it](#getting-it) says, or give `TCS_HELPERS`.

- `tcs-helpers: the checkout at /path is version 0.18.0, and 0.19.0 is required: update it with git pull`

  The project needs something newer than this checkout. Run `git pull`
  in the checkout, as [Keeping it up to date](#keeping-it-up-to-date)
  says.

**When checking**

- `rust-current: Rust stable-x86_64-unknown-linux-gnu is 1.100.1 (...), and a newer stable is out. Run: rustup update stable`

  Run `rustup update stable`, then the check again.

- `rust-current: rustup could not say whether a newer stable Rust is out -- is there a network? -- so it is not checked`

  A warning, not a failure: rustup could not reach the network. The check
  passes; run it again when the network is back.

- `release-set: tcslog/Cargo.toml:3: tcslog is 0.6.0 here and 0.7.0 in the release set: make them the same`

  The crate's own version differs from `release-set.toml`'s. Change
  whichever is wrong; [Moving the set](#moving-the-set) gives the order.

- `release-set: Cargo.toml:21: [dependencies] takes tcslog from ../tcslog/tcslog, a checkout of another project: take it from crates.io, as tcslog = "=0.7.0"`

  A dependency points at a checkout beside the project. Take it from
  crates.io, and test against checkouts with `make whole-set` instead:
  see [Testing the set before it is
  published](#testing-the-set-before-it-is-published).

- `operational-names: error: tcspecial, operational code, built from tcs-diagram, a non-operational name: take the dependency out, ...`

  Operational code depends on a tool. Take the dependency out, or, if
  the crate really runs on a vehicle or in the MOC, rename it: see
  [Operational names](#operational-names).

- `operational-names: error: categories.toml: newdir/ is in no category: list it, or each directory under it`

  A new directory needs a line in the project's `categories.toml`: see
  [Code categories](#code-categories).

**When committing**

- `html-pages: docs/manual.rst has changes that are not staged, so its page cannot be built from what is committed: stage them, or stash them (git stash --keep-index)`

  Stage the rest of the file's changes, or stash them, and commit again.

- `These pages were behind their sources, and are made again now: commit them`

  `make html-check` found pages older than their sources, and has
  rebuilt them. Commit the pages it lists; running it again then passes.

**When packaging and installing**

- `tcslog needs a C library newer than glibc 2.35:`

  The packages were built on a system newer than the ones they are for,
  usually by `make packages` rather than `make portable-packages`. Build
  them with `make portable-packages`: see [Building packages for older
  systems](#building-packages-for-older-systems).

- `install-packages.sh: make install and make uninstall do not know how packages are installed on this system, whose /etc/os-release says ID=... ID_LIKE=...: give PACKAGE_FORMAT=deb or ...`

  Say which kind of package the system takes, and if need be its
  installer: `make install PACKAGE_FORMAT=rpm INSTALLER=zypper`.

- `install-packages.sh: build/packages/tcslog_0.7.0-1_amd64.deb was not built, because dpkg-deb is not installed: install it (...) and run make install again`

  Install the tool it names, then run `make install` again.

## Uninstalling

Since nothing is installed, removing tcs-helpers is removing its checkout:

```sh
rm -rf ~/working/tcs-helpers
```

The projects then cannot build their packages until it is cloned again;
everything else they do -- building, testing, their own documentation --
does not use it.

Version 0.1.0 was installed rather than used from a checkout, with
`make install` putting the `tcs-helpers` command in `~/bin` and an empty
`~/lib/tcs-helpers`. On a machine where that was done, remove them before
removing the checkout:

```sh
cd ~/working/tcs-helpers
make uninstall
```

That removes `~/bin/tcs-helpers` and `~/lib/tcs-helpers`, or the same under
the `PREFIX`, `BINDIR` and `DATADIR` that `make install` was given, if any
were.

## This documentation

This file, `README.md`, is the documentation, in Markdown. `make
index.html` writes `index.html` from it with pandoc, for reading in a
browser; this checkout's own pre-commit hook does that and commits the two
together once `make hooks` has been run here.

## Checking

`make check` checks tcs-helpers itself. It runs:

- `make copy-check`, the copy check of [The copy check](#the-copy-check)
  over every file git tracks here, with the sources in `../tcs-xtce`'s
  references, or `TCS_XTCE`'s;
- `bin/operational-names --self-test`, which holds the rule to names it
  must judge rightly;
- `bin/release-set --self-test`, which holds its reading of Cargo's and
  Python's version requirements to cases worked by hand;
- `bin/rust-current --self-test`, which holds its reading of `rustup
  check` to what rustup writes;
- a compile of `third-party-notices.py`;
- `cargo fmt --check`, `cargo clippy` with every warning an error, and
  `cargo test` in `copy-check`;
- shellcheck on every script, and on `links.sh.in` and `check.sh.in`
  with their placeholders filled in;
- `tests/kernel-dummies-guard.sh`, which holds `kernel-dummies-guard` to
  refusing a set others can use and a machine that is not virtual without
  `--on-this-host`, with stand-ins for `sudo` and
  `systemd-detect-virt`;
- `tests/never-packaged.sh`, which holds `never-packaged.sh` to refusing
  a .deb that holds one of those scripts, and passing one that does not;
- the tests of [the merge queue](#the-merge-queue), each run against
  temporary queue and work directories, so that nothing is fetched,
  pushed or merged: `tests/cts-queue-single-lock.sh`, that a single run
  waits for its slot before it touches its item;
  `tests/cts-queue-train-lock.sh`, that train runs follow one another
  through `slots/train.lock`, and that `--no-wait` refuses;
  `tests/cts-queue-train-owner.sh`, that a train reads the GitHub owner
  from `origin` and is refused where `origin` is not on GitHub;
  `tests/cts-queue-clean-build-output.sh`, that build directories and
  the links to them are removed and sources kept;
  `tests/cts-queue-copy-references.sh`, that fetched reference files are
  copied and tracked ones left alone;
  `tests/cts-queue-refresh.sh`, that what is generated is brought up to
  date, by `make refresh` or its three parts, before the quick checks,
  and those before the full check, and that a failed refresh stops the
  checks and removes what it built; and
  `tests/cts-queue-page-conflicts.sh`, that `cts-queue-merge` resolves a
  merge whose conflicts are only in generated pages and builds the pages
  again from the merged source in a commit of their own, and stops on a
  conflict in any other file, on a page build that fails or leaves out a
  page, and on a build that changes another tracked file;
- `packaging/test-check.sh`, which makes installation checks with
  `make-check.sh` and runs them on stand-in programs that pass, fail and
  hang, holding their output and exit status to what is promised;
- `packaging/test-install-packages.sh`, which runs `install-packages.sh`
  against os-release files and stand-in installers of its own and checks
  the command it would have run on each system. `install-packages.sh`
  reads the os-release file `TCS_OS_RELEASE` names in place of
  `/etc/os-release`, for testing.

`packaging.mk` is checked by the projects' own `make packages` and `make
lint-packages`.

## License

Licensed under either of the Apache License, Version 2.0, in
`LICENSE-APACHE`, or the MIT license, in `LICENSE-MIT`, at your option.
