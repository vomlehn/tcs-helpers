# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog][kac], and the project follows
[Semantic Versioning][semver]. A project states the oldest version it
needs, which `tcs-helpers --require` checks.

[kac]: https://keepachangelog.com/en/1.1.0/
[semver]: https://semver.org/spec/v2.0.0.html

## [Unreleased]

### Added

- `bin/cts-queue` brings everything generated in the checked tree up to
  date before its checks, after merging main in: the project's
  `make refresh`, or `make generate python c-runtime` where it has none,
  so that no check reads code generated before the merge. A refresh that
  fails stops the checks, and the build output of a run stopped by its
  quick checks is removed too. The quick checks also run tcs-xtce's
  `tests/demo_readings_check.py` where it is there. Tested by
  `tests/cts-queue-refresh.sh`.

- `bin/cts-queue`'s quick checks, run before the full check, also run
  the project's `changelog-check`, rustfmt on the Rust files the branch
  changes, and the Python layout check, with pyalign built once into the
  queue's own `tools-target` directory, so that a train that would fail
  on formatting fails in seconds rather than after its 40-minute check.

- The pre-commit hook runs a project's `python-layout` target, where its
  Makefile has one, with `PYTHON_LAYOUT=--staged`, and refuses a commit
  whose staged Python isn't laid out as the project lays it out.

- `bin/cts-queue`, the merge queue of tcs-xtce, with its helpers
  `bin/cts-queue-clean-build-output` and `bin/cts-queue-copy-references`
  and its tests, moved here from a directory of their own: it checks,
  pushes and merges tcs-xtce branches one at a time, or as a merge train
  that finds a failing branch by bisection. Its queue and work
  directories default to `$HOME/working/cts-queue` and `$HOME/working`,
  and a train reads the GitHub owner from the checkout's `origin`. See
  "The merge queue" in README.md. It follows a symbolic link to itself,
  such as the queue directory's `cts-queue.sh`, to find its helpers, and
  refuses to start, naming the helper, when one isn't beside it. Run
  without a SLOT or without any ITEM, it says which is missing, prints
  its usage and exits with status 2.
- `.gitattributes`: git merges CHANGELOG.md with its union driver, so
  branches that each add a line under Unreleased merge with no conflict,
  and marks index.html `linguist-generated`, a page made from README.md.

### Changed

- `cts-queue` merges through a new helper, `bin/cts-queue-merge`. A
  merge whose conflicts are all in generated pages, the files a
  project's `.gitattributes` marks `linguist-generated`, keeps the
  branch's side of each; after the last merge, of `main` into an item or
  of a train's items, the pages are built again once, from the merged
  sources, in a commit of their own. The pages were rebuilt inside each
  merge commit, at every merge whose pages conflicted, and found by the
  name `*.html`, which also took in pages written by hand. A project's
  pages must now be marked for the queue to resolve their conflicts.
  Tested by `tests/cts-queue-page-conflicts.sh`.

- The release set is 2026.12.18-01, with tcs-xtce and tcsxtce-parse at
  0.8.2, which reads a value set raw as an engineering value while it
  packs. The other crates are as in 2026.12.08-01.
- `html-pages` compares pages with SHA-256 (`sha256sum`), not MD5, as
  TCS now hashes with SHA-256 throughout. `DEBIAN/md5sums` stays MD5,
  since the .deb format names that file and dpkg reads only MD5 from it.
- American spelling throughout: "license", not "licence", in prose and
  names. The standard license texts are in `packaging/licenses`, which was
  `packaging/licences`; the texts themselves are unchanged.

## [0.25.0] - 2026-12-13

### Added

- `bin/mkusb` and `bin/rmusb`, with `bin/usb-rule`, which both source: a
  dummy USB bus, `dummy_hcd`, whose device controller and host controller
  are joined in the one kernel, and `raw_gadget`, through which a test
  plays a device on it. A udev rule under `/run` gives the user who ran it
  `/dev/raw-gadget` and the usbfs node of every device on `dummy_hcd`'s
  bus but its root hub. `bin/mk-kernel-dummies` and
  `bin/rm-kernel-dummies` take the new kind, `usb`, which `all` includes
  and the default leaves out, as it leaves out the camera.

## [0.24.0] - 2026-12-12

### Added

- `bin/mkv4l2` and `bin/rmv4l2`, with `bin/v4l2-rule`, which both source:
  a dummy camera, a capture device of `vivid`, the kernel's virtual video
  driver, loaded with one HDMI input so that it scales to any frame size,
  and given by a udev rule under `/run` to the user who ran it.
  `bin/mk-kernel-dummies` and `bin/rm-kernel-dummies` take the new kind,
  `v4l2`, which `all` includes and the default leaves out, as it leaves
  out IIO's and the PTP clock's.

## [0.23.0] - 2026-12-12

### Added

- `bin/mkphc` and `bin/rmphc`, with `bin/phc-rule`, which both source:
  a dummy PTP hardware clock, a `netdevsim` device's, which the kernel's
  `ptp_mock` keeps, given by a udev rule under `/run` to the user who ran
  it. `bin/mk-kernel-dummies` and `bin/rm-kernel-dummies` take the new
  kind, `phc`, which `all` includes and the default leaves out, as it
  leaves out IIO's.

## [0.22.0] - 2026-12-12

### Added

- `packaging/install-tools.sh` takes `PROJECT_OPTIONS`, the options a
  project's `bin/install-tools` takes itself, such as tcspecial's
  `--kernel-dummies`, and shows them in its usage line.

### Fixed

- `packaging/install-tools.sh` names an option it does not know, rather
  than printing only the usage line, which left out the project's own
  options.

## [0.21.0] - 2026-12-12

### Added

- Kernel dummy devices: `bin/mk-kernel-dummies`, `bin/rm-kernel-dummies`
  and the `mk` and `rm` script for each kind -- CAN, GPIO, I2C, IIO and
  uinput -- moved here from tcspecial's `bin/`, so that they are never
  installed or packaged, and `bin/kernel-dummies-guard`, which each
  sources first: it refuses a set anyone but its owner can read, write or
  run, and a machine that is not a virtual machine unless
  `--on-this-host` comes first. `tests/kernel-dummies-guard.sh`, run by
  `make check`, tests it.
- `packaging/never-packaged.sh`, run by `lint-packages.sh`: refuses a
  package that holds any of those scripts. `tests/never-packaged.sh`, run
  by `make check`, tests it.
- `install-tools.sh`: `DEVICES`, the device files a project's tests open,
  which no package gives a user, such as `/dev/kvm`. One that is missing,
  or that whoever runs it cannot open, is said, with the group to join;
  neither fails the run.

## [0.20.0] - 2026-12-11

### Added

- Installation checks: `packaging/check.sh.in`, the template of the
  script each package with programs installs as
  `/opt/tcs/libexec/check/<package>`, which tests its programs in a few
  seconds with no root, network or display; `packaging/make-check.sh`,
  which a project's install-files runs, as `MAKE_CHECK`, to make it from
  the template and the package's own checks; and packaging.mk's
  `check-stage` and `check-installed`, which run the checks on the
  stages or the installed packages. `make lint-packages` runs shellcheck
  on the checks, and `make check` runs `packaging/test-check.sh`.

## [0.19.0] - 2026-12-10

### Added

- `packaging/install-tools.sh`, the body of every project's
  `bin/install-tools`, which had been copied into tcspecial, tcslog and
  tcs-xtce and had drifted: only tcs-xtce's brought an installed stable
  Rust up to date. A project's script now says only what the project
  needs, and reads this.
- `packaging/make-releases.sh`, which creates the GitHub releases a
  project's tags have and its releases page does not, from the notes in
  its `docs/release-notes`. tcslog and tcslog-tools each had a copy that
  listed its versions by hand, and tcslog's list had fallen behind; the
  versions are now the notes there are.

## [0.18.0] - 2026-12-09

### Added

- `glibc-check.sh` reads every ELF file in the packages for the glibc
  versions it needs, and fails one that needs a newer glibc than
  `PACKAGE_GLIBC`, 2.35 by default, the portable build's. `make
  lint-packages` runs it, and `make publish-release` runs it before
  publishing anything, so that no release carries a program built on the
  developer's newer system, as tcscrc's and tcs-xtce's once nearly did.

### Changed

- `lint-packages.sh` and `release.sh` take the glibc version as an
  argument, after the rpmlint settings and the attributions; packaging.mk
  gives it.

## [0.17.4] - 2026-12-08

### Fixed

- The portable build has rustfmt and maturin, without which tcs-xtce's
  packages could not be built: its generator formats the code it writes,
  which rustup's minimal profile leaves rustfmt out of, and its packages
  install the wheels maturin builds.
- The portable build's image is built again whenever its Containerfile
  changes, rather than only when asked with `PORTABLE_REBUILD=1`, so that
  a change to it reaches every build.

## [0.17.3] - 2026-12-08

### Changed

- The Python distributions are out of the release set, none being on
  PyPI until the Rust and C/C++ code under them is settled. They come
  back as `release-set.toml`'s `[python]` table when they are to be
  published. The set without them is `2026.12.08-01`: its crates are
  2026.12.08's, which named the Python distributions too.

## [0.17.2] - 2026-12-08

### Changed

- A second release set the same day takes its sequence number after a
  hyphen, `2026.12.08-01`, not a dot; `bin/release-set` refuses the
  dot.

## [0.17.1] - 2026-12-08

### Changed

- A release set is named, and tagged, for the day it is released:
  `YYYY.MM.DD`, with `.NN` for a second set the same day.
  `release-set.toml` names this one `2026.12.08`, and `bin/release-set`
  refuses a name in any other form. See README.md's "Naming and tagging
  the set".

## [0.17.0] - 2026-12-08

### Added

- `release-set --cargo-home DIR -- COMMAND...` runs the command with
  that cargo home and puts every lock file git tracks back as it was
  afterwards, however the command ends.

### Fixed

- A build with the cargo home `--cargo-home` writes rewrote the
  project's `Cargo.lock` to take the set's crates from the checkouts,
  which is how tcswebasm came to commit one so. Build through the
  command form above, which keeps the locks.

## [0.16.0] - 2026-12-08

### Added

- `release-set --cargo-home DIR`, which writes a cargo home that builds a
  project from the checkouts beside it, every crate of the release set
  patched to the checkout that holds it, so that the set can be tested
  as a whole before any of it is published. See README.md's "Testing the
  set before it is published".

## [0.15.1] - 2026-12-08

### Changed

- The release set has tcs-xtce at 0.8.1, whose runtime, tcsxtce, builds
  without CORE-MATH's C for a target with no C library, such as the
  browser's.

## [0.15.0] - 2026-12-08

### Added

- `release-set.toml`, the release set: every TCS deliverable at the
  version released with the others, and `bin/release-set`, which holds a
  project to it. A project runs it from `make release-set`, which its
  `make check` runs and the pre-commit hook runs when a commit changes a
  Cargo manifest or lock file or a `pyproject.toml`. See README.md's "The
  release set".

## [0.14.0] - 2026-12-03

### Added

- `packaging/third-party-notices.py --also <workspace> [<crate>...]`, for
  a package built in more than one Cargo workspace: one file lists every
  crate compiled into any of them, once, and leaves out the crates of
  any of the workspaces, which are the package's own. One workspace is
  given as before.

## [0.13.0] - 2026-11-22

### Changed

- `bin/html-pages` builds a directory's README, `README.rst` or
  `README.md`, into `index.html`, the page a web server gives for the
  directory, where the directory's Makefile has a rule for it, and into
  `README.html` where it has not yet, so a project converts a directory
  at a time. tcs-helpers' own page is `index.html`.

## [0.12.0] - 2026-11-22

### Added

- `bin/rust-current`, which fails where a project would be built with a
  Rust other than the newest stable: a toolchain other than the stable
  channel, or a stable that a newer release has overtaken, saying to run
  `rustup update stable`. Offline, or without rustup, it warns and passes.
  Every project runs it from `make rust-current`, beside the
  `rust-toolchain.toml` that keeps its builds on the stable channel: see
  "The newest stable Rust" in README.md.

## [0.11.0] - 2026-11-14

### Changed

- `third-party-notices.py` prints each license and notice file the Rust
  standard library's notices quote once, numbered with the crates' own
  texts, where it printed the notices as the toolchain wrote them: the
  same few texts were quoted over two hundred times. A package's
  `THIRD-PARTY-NOTICES` goes from about 1.5 MB to about 250 KB, every
  distinct text still in it.

### Added

- `packaging/build-deb.sh` builds a package with no programs or libraries
  in it, such as one of headers and Python alone, when its control file
  names no `@SHLIBS@`; one that names it and has none was not staged, and
  is still refused.

### Fixed

- `html-pages check` in a directory with no page git tracks yet waited for
  ever, md5sum given no file reading its standard input; it now has
  nothing to compare.

## [0.10.0] - 2026-11-14

### Changed

- Production code is called operational code, and the rest is in five
  categories: software tools, verification tools, infrastructure,
  analysis tools and examples. README.md's "Code categories" defines all
  six. `bin/production-names` is `bin/operational-names`, and a project's
  `make production-names` is `make operational-names`; the naming rule
  is unchanged.

### Added

- `categories.toml`, at the top of every TCS project, puts each of its
  directories, or files, in a category. `operational-names` holds it to
  the project: every file git tracks in a directory is in a category,
  every path covers something, and the crates and Python packages in
  operational paths, and only they, have operational names. The
  pre-commit hook runs it when a commit changes `categories.toml` or adds
  a file too.

## [0.9.0] - 2026-11-13

### Added

- `bin/production-names`, the one statement of the rule that TCS names
  say whether code is production code -- a letter, or nothing, after
  `tcs` or `tcslog` -- or not -- a hyphen or an underscore -- and the
  check that a project's production crates, its installed build and its
  production Python packages are built from and import only production
  code. Each project runs it from `make production-names`, part of its
  `make check`. `--desk-feature` makes a feature such as tcspecial's
  visual window a warning, and `--except` a dependency not yet brought
  into line. `--self-test` holds the rule to names it must judge rightly,
  which `make check` here runs.

### Changed

- The pre-commit hook runs the project's `make production-names` before
  rebuilding pages, when the commit changes a Cargo manifest or lock file,
  a `pyproject.toml` or Python, and refuses the commit if it fails.

## [0.8.0] - 2026-11-11

### Added

- `make publish-release` in `packaging.mk`, with `packaging/release.sh`:
  builds the packages and publishes them as the GitHub release of
  `RELEASE_TAG` (`v$(VERSION)` unless given), with the notes in
  `RELEASE_NOTES` and, after them, each attribution the project names in
  `RELEASE_ATTRIBUTION`, from `packaging/attribution`. It stops before
  publishing anything if the tag is not on GitHub, the release exists,
  or a package has no `THIRD-PARTY-NOTICES`. It is not `release`, which
  tcspecial's Makefile has for a release build.
- `packaging/attribution/slint.md`, the "Made with Slint" badge that
  Slint's royalty-free license asks to be shown where the programs are
  downloaded, for the projects whose programs are built with Slint.

## [0.7.0] - 2026-11-11

### Added

- `bin/html-pages` and the pre-commit hook `githooks/pre-commit`, which
  keep a project's committed HTML pages up to date: the hook rebuilds the
  page of each `.rst` or `.md` source a commit changes and adds it to the
  commit, and `html-pages check DIR...` fails, naming them, where a page
  is behind its source. A project's `make hooks` sets `core.hooksPath` to
  `githooks`.

## [0.6.0] - 2026-11-10

### Added

- `packaging/third-party-notices.py`, which writes the notices a package
  owes the Rust crates compiled into it, and the Rust standard library:
  each crate with its license, the one it is taken under where it offers
  a choice, and the texts of the license and notice files it ships, each
  printed once. A project's `install-files` runs it, as
  `$(THIRD_PARTY_NOTICES)`, to put `THIRD-PARTY-NOTICES` in each package
  of compiled code, since nearly every crate's license requires its
  notices to go with every copy. `packaging/licences` holds the standard
  texts it gives a crate that ships none.

## [0.5.0] - 2026-10-31

### Changed

- The dry run of `make install` and `make uninstall` is `DRY_RUN=1`,
  where it was `SIMULATE=1`: tcspecial's own `SIMULATE` chooses which
  payloads its run targets simulate, and the one name meant two things.

## [0.4.0] - 2026-10-30

### Added

- `install` and `uninstall` in `packaging.mk`. `make install` builds the
  packages, both kinds, as whoever runs make, and installs those of the
  kind this system takes with its usual installer: `apt-get` on Debian
  and Ubuntu, `dnf`, or `yum` without it, on Fedora and Red Hat's, and
  `zypper` on SUSE's, as the `ID` and `ID_LIKE` of `/etc/os-release` say.
  `make uninstall` removes the packages with the same installer. Only the
  installer runs privileged, under `SUDO`, which is `sudo` unless make
  runs as root. `SIMULATE=1` runs the installer's no-change mode without
  `SUDO`; `PACKAGE_FORMAT=deb|rpm` and `INSTALLER=<command>` override
  the choice. Both stop, naming `install-files` and `uninstall-files`,
  when given `DESTDIR` or a `PREFIX` other than `/opt/tcs`.
- `packaging/install-packages.sh`, which chooses the kind and the
  installer and runs it for those targets, and
  `packaging/test-install-packages.sh`, which `make check` runs to test
  its choices against stand-in installers.

### Changed

- `STAGE_TARGET` defaults to `install-files`, the project's copy of its
  files into `DESTDIR`, which is what a project's `make install` was. A
  project renames its `install` and `uninstall` to `install-files` and
  `uninstall-files`, and includes `packaging.mk` only where
  `install-packages.sh` is there, so that an older checkout stops at the
  `tcs-helpers` check.
- `make deb` without `dpkg-deb` says so and builds nothing, without
  failing, as `make rpm` does without `rpmbuild`, so that `make packages`
  builds what it can.
- The RPMs are given `tcs_release`, `DEB_REVISION`, for their spec's
  `Release`, so that a .deb and its RPM have the same revision and
  `install` can name both files exactly. `lint-packages` checks those
  files alone, not every revision in `build/packages`.

## [0.3.0] - 2026-10-30

### Added

- `packaging/packaging.mk`, the make rules for `stage`, `deb`, `rpm`,
  `packages`, `lint-packages`, `links` and `unlinks` that the TCS projects
  each had, for a project's Makefile to include. A project gives it its
  `PACKAGES`, and, as it needs them, `RPM_DEFINES`, `LINT_SCRIPTS`,
  `STAGE_TARGET`, `STAGE_VARS` and `TCS_SOURCE`.
- `packaging/build-deb.sh`, which builds a package's .deb from its stage
  for `packaging.mk`, as tcs-xtce's and tcspecial's copies did. It takes
  the control file and maintainer scripts from the project's
  `packaging/deb/<package>/DEBIAN`, replaces `@SHLIBS@` in the control file
  with what `dpkg-shlibdeps` finds, makes every file under `/etc` a
  conffile and writes a `shlibs` entry for each shared library.

## [0.2.0] - 2026-10-30

### Added

- `packaging/lint-packages.sh`, `packaging/debian-files.sh` and
  `packaging/links.sh.in`, the packaging scripts the TCS projects each
  carried a copy of. `debian-files.sh` takes the project's `packaging/deb`
  directory as its first argument, where it found it beside itself before.

### Changed

- tcs-helpers is used from its checkout, `../tcs-helpers` beside a
  project or wherever `TCS_HELPERS` says, and is no longer installed:
  `make install` is gone, and `tcs-helpers --datadir` with it.
- `make uninstall` removes what 0.1.0's `make install` put in `~/bin` and
  `~/lib`.

## [0.1.0] - 2026-10-30

### Added

- `make install`, `make uninstall` and `make check`, installing into
  `~/bin` and `~/lib/tcs-helpers` by default.
- `tcs-helpers --version`, `--datadir` and `--require VERSION`.
