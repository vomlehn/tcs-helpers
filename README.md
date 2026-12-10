# tcs-helpers

tcs-helpers holds the one copy of what the TCS projects -- tcs-xtce, tcslog,
tcslog-tools and tcspecial -- share for building their packages: the make
rules and the scripts they run. Each project used to carry its own copy of
these, and the copies drifted apart; now there is one, and the projects use
it from where it is.

It is not installed. A project uses it from a checkout of this repository,
by default the one beside the project, `../tcs-helpers`, so that cloning it
next to the projects is all it takes, and nothing is put in `~/bin`, `/usr`
or `/opt`.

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

## Using it from a project

A project's packaging -- `make install`, `make uninstall`, `make
install-files`, `make uninstall-files`, `make stage`, `make deb`, `make
rpm`, `make packages`, `make lint-packages`, `make links` and `make
unlinks` -- runs what it needs from the checkout. All but `make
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

What the projects use from it, all in `packaging/`:

| File | What it does |
|---|---|
| `packaging.mk` | The make rules for `install`, `uninstall`, `stage`, `deb`, `rpm`, `packages`, `lint-packages`, `links` and `unlinks`, which a project's Makefile includes |
| `install-packages.sh` | Installs the packages `make packages` built, or removes them, with this system's installer, for `make install` and `make uninstall` |
| `build-deb.sh` | Builds a package's .deb from its stage, for `make deb`, from the control file and maintainer scripts in the project's `packaging/deb/<package>/DEBIAN` |
| `lint-packages.sh` | Runs lintian, rpmlint and shellcheck on what `make packages` built, and `glibc-check.sh`, for `make lint-packages` |
| `glibc-check.sh` | Fails a package any of whose programs or libraries needs a newer glibc than `PACKAGE_GLIBC`, for `make lint-packages` and `make publish-release` |
| `debian-files.sh` | Adds to a .deb the files Debian expects outside `/opt/tcs`: the copyright, `changelog.Debian.gz`, lintian overrides, the ldconfig trigger and `DEBIAN/md5sums`. It is given the project's `packaging/deb` directory, which holds what differs between projects |
| `third-party-notices.py` | Writes `THIRD-PARTY-NOTICES`, the notices a package owes the Rust crates compiled into it: see below |
| `release.sh` | Publishes the packages as a GitHub release, for `make publish-release`: see below |
| `portable/` | The portable build: `Containerfile`, an Ubuntu 22.04 image with what building and packaging every project needs, and `portable.sh`, which builds a project's packages in it, for `make portable-packages`: see below |
| `cite.sh` | Brings a project's `CITATION.cff` to a release, its version and date, and commits and pushes it; `release.sh` runs it once a release is published: see below |
| `attribution/` | The attributions a licence asks to be shown where packages are downloaded, which `make publish-release` adds to a release's notes |
| `links.sh.in` | The template of each package's `<package>-links` script, which links its programs into `/usr/local/bin` |

What differs between projects -- their `make install-files`, Debian control files
and maintainer scripts, RPM specs, `copyright.in`, rpmlint settings and
install hooks -- stays in each project.

## HTML pages

A project commits each HTML page beside the reStructuredText or Markdown
it is built from, so that it can be read without building it. Two things
keep those pages up to date, both from `bin/html-pages`:

- The pre-commit hook, `githooks/pre-commit`, which also checks the names
  first: see [Operational names](#operational-names). For each `.rst` or `.md`
  file a commit changes whose directory's Makefile has a rule for its
  page, it rebuilds the page and adds it to the commit.
- A source's page has its name, `NAME.rst` or `NAME.md` making
  `NAME.html`, except a directory's README: `README.rst` or `README.md`
  makes `index.html`, the page a web server gives for the directory, so
  that a project's site has a page at every directory, while the README
  keeps the name GitHub shows when the directory is browsed, and Cargo
  and PyPI read. Where the directory's Makefile has no rule for
  `index.html` yet, the README's page is `README.html`, as it was. It refuses a
  commit whose staged source also has changes that are not staged, since
  the page would be built from text the commit does not hold. A
  project's `make hooks` points git's `core.hooksPath` at this checkout's
  `githooks`.
- `html-pages check DIR...`, which a project's `make html-check` runs. It
  rebuilds every page in each directory and fails, naming them, where any
  was behind its source, which catches a commit made without the hook.
  The pages it found behind are already rebuilt, and need only
  committing.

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
is in a directory no path covers, where a path covers nothing git
tracks, and where a crate or Python package has an operational name and is not in an
operational directory, or is in one and has another name.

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

## Third-party notices

Nearly every Rust crate's licence -- MIT, Apache-2.0, the BSD licences,
Zlib, Unicode-3.0, the SIL Open Font License of a font a crate embeds --
requires its copyright and licence notices to go with every copy, and a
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
its licence; where it offers a choice, the one taken, which is the first
in the script's `PREFERRED` list; and every licence and notice file it
ships, their texts following the list, each printed once. A crate that
ships none gets the standard text of its licence from `packaging/licences`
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
quote the licence and notice files of every crate the library is built
from: over two hundred and fifty, most of them the same few texts. Each
is numbered with the crates' own texts, so that it too is printed once,
and the notices say `Text [n]` where they quoted it. That takes a
package's `THIRD-PARTY-NOTICES` from about 1.5 MB to about 250 KB, every
text still in it.

Slint is offered under GPL-3.0, its royalty-free licence for desktop
applications and a commercial one; the projects take the royalty-free
one, which they meet with Slint's attribution badge in their READMEs.

cargo runs offline, so the workspace must have been built, as
`install-files` has done by then.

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

The image, `tcs-portable-build`, is built from `packaging/portable/Containerfile`
the first time, and again whenever the Containerfile changes, the image
being labelled with its checksum; `PORTABLE_REBUILD=1` builds it again
too, with the newest Rust and Ubuntu's updates. It has rustfmt, which
tcs-xtce's generator formats its code with, and maturin, which builds the
wheels tcs-xtce's packages install. The directory holding the project, and so the
checkouts beside it, is mounted at the same path, and the build runs as
whoever runs it. Cargo builds into `target/portable`, apart from the
host's `target`, and keeps its downloads between builds in the volume
`tcs-portable-cargo`. The `.deb` files are compressed with xz, which
every dpkg reads, rather than zstd, which older ones do not.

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
`packaging/attribution/<name>.md`: a licence of something compiled into
the packages may ask to be credited where the packages are downloaded,
as Slint's royalty-free licence does, and the project says so once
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

`make check` runs `bin/operational-names --self-test`, which holds the rule
to names it must judge rightly, `bin/release-set --self-test`, which holds
its reading of Cargo's and Python's version requirements to cases worked
by hand, and `bin/rust-current --self-test`, which
holds its reading of `rustup check` to what rustup writes, compiles `third-party-notices.py`, runs
shellcheck on every
script, `links.sh.in` with its
placeholders filled in, and `packaging/test-install-packages.sh`, which
runs `install-packages.sh` against os-release files and stand-in
installers of its own and checks the command it would have run on each
system. `install-packages.sh` reads the os-release file `TCS_OS_RELEASE`
names in place of `/etc/os-release`, for testing. `packaging.mk` is checked by the projects' own
`make packages` and `make lint-packages`.

## License

Licensed under either of the Apache License, Version 2.0, in
`LICENSE-APACHE`, or the MIT license, in `LICENSE-MIT`, at your option.
