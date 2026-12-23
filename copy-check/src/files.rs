//! The files a check reads: those named, those in directories named,
//! those git tracks, or those staged for a commit.
//!
//! Some files are never the project's own words, and are left out
//! wherever they come from ([`excluded`]): the license texts, the
//! vendored cFS and F´ trees, Cargo's build output and git's own files.
//! Directories are walked without following symbolic links, so that a
//! link can't lead the walk round in a loop; a link named on the command
//! line is read as the file it leads to.

use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use crate::Error;

/// Directories whose contents are never the project's own words: git's
/// own files, Cargo's build output, and the vendored cFS and F´ trees,
/// which are never edited.
const SKIPPED_DIRS: &[&str] = &[".git", "cfs", "fprime", "target"];

/// The start of the name of a license text, which is the license's
/// words, not the project's: `LICENSE-APACHE`, `LICENSE-MIT`. A file
/// named `LICENSE` alone is one too.
const LICENSE: &str = "LICENSE-";

/// Tells whether a path is left out of every check: it is a license
/// text, or it is inside a directory of [`SKIPPED_DIRS`].
///
/// # Arguments
///
/// * `path` - the path, relative or absolute.
///
/// # Returns
///
/// `true` where it is left out.
pub fn excluded(path: &Path) -> bool {
    let n = path.components().count();
    path.components().enumerate().any(|(i, c)| match c {
        Component::Normal(s) => {
            let s = s.to_string_lossy();
            (i + 1 < n && SKIPPED_DIRS.contains(&s.as_ref()))
                || (i + 1 == n && (s.starts_with(LICENSE) || s == "LICENSE"))
        }
        _ => false,
    })
}

/// How many of a file's first lines are searched for the `@generated`
/// marker: five, as rustfmt's `format_generated_files` setting does.
const MARKER_LINES: usize = 5;

/// The file Sphinx writes into every HTML build: a directory holding it
/// is Sphinx's output, with everything under it.
const SPHINX_INVENTORY: &str = "objects.inv";

/// Tells whether a file is generated, and so not the project's own
/// writing to check: its reference is what it was made from. A file is
/// generated where `@generated` is in its first [`MARKER_LINES`] lines,
/// the marker generated code carries, or where a directory above it
/// holds [`SPHINX_INVENTORY`], as a committed Sphinx build does.
///
/// # Arguments
///
/// * `path` - the file, relative to the current directory or absolute.
/// * `text` - its text.
///
/// # Returns
///
/// `true` where it is generated.
pub fn generated(path: &Path, text: &str) -> bool {
    text.lines()
        .take(MARKER_LINES)
        .any(|l| l.contains("@generated"))
        || path
            .ancestors()
            .skip(1)
            .any(|d| d.join(SPHINX_INVENTORY).is_file())
}

/// Lists the files under a directory, without following symbolic links,
/// leaving out [`excluded`] ones.
///
/// # Arguments
///
/// * `dir` - the directory.
/// * `out` - where to add the files, in sorted order.
///
/// # Errors
///
/// [`Error::Io`] where a directory can't be read.
fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), Error> {
    let io = |e: std::io::Error| Error::Io {
        path: dir.display().to_string(),
        message: e.to_string(),
    };
    let mut entries = Vec::new();
    for e in fs::read_dir(dir).map_err(io)? {
        entries.push(e.map_err(io)?);
    }
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let p = e.path();
        let t = e.file_type().map_err(io)?;
        if t.is_dir() {
            if !SKIPPED_DIRS.contains(&e.file_name().to_string_lossy().as_ref())
            {
                walk(&p, out)?;
            }
        } else if t.is_file() && !excluded(&p) {
            out.push(p);
        }
    }
    Ok(())
}

/// Lists the files named, and the files under the directories named.
///
/// # Arguments
///
/// * `paths` - the files and directories.
///
/// # Returns
///
/// The files, those under each directory in sorted order, without the
/// [`excluded`] ones.
///
/// # Errors
///
/// [`Error::Io`] where a path doesn't exist or a directory can't be
/// read.
pub fn named(paths: &[PathBuf]) -> Result<Vec<PathBuf>, Error> {
    let mut out = Vec::new();
    for p in paths {
        let m = fs::metadata(p).map_err(|e| Error::Io {
            path: p.display().to_string(),
            message: e.to_string(),
        })?;
        if m.is_dir() {
            walk(p, &mut out)?;
        } else if !excluded(p) {
            out.push(p.clone());
        }
    }
    Ok(out)
}

/// Runs git in a directory and gives what it prints.
///
/// # Arguments
///
/// * `dir`  - the directory; empty for the current one.
/// * `args` - git's arguments.
///
/// # Returns
///
/// What git printed.
///
/// # Errors
///
/// [`Error::Git`] where git can't be run or fails.
fn git(dir: &Path, args: &[&str]) -> Result<Vec<u8>, Error> {
    let command = format!("git {}", args.join(" "));
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .map_err(|e| Error::Git {
            command: command.clone(),
            message: e.to_string(),
        })?;
    if !out.status.success() {
        return Err(Error::Git {
            command,
            message: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        });
    }
    Ok(out.stdout)
}

/// Tells whether a git mode is a regular file's: not a symbolic link,
/// whose contents are a path, nor a submodule, which is another
/// repository and is checked there.
///
/// # Arguments
///
/// * `mode` - the mode, in octal, as git writes it.
///
/// # Returns
///
/// `true` for a regular file, executable or not.
fn regular(mode: &str) -> bool {
    mode == "100644" || mode == "100755"
}

/// Reads git's NUL-separated output as text.
///
/// # Arguments
///
/// * `bytes` - the output.
///
/// # Returns
///
/// The text.
///
/// # Errors
///
/// [`Error::Git`] where it names a file whose name isn't UTF-8.
fn text(bytes: Vec<u8>) -> Result<String, Error> {
    String::from_utf8(bytes).map_err(|_| Error::Git {
        command: "git".to_string(),
        message: "it named a file whose name isn't UTF-8; rename the \
                  file"
            .to_string(),
    })
}

/// Picks the regular files out of `git ls-files -z -s`, each once.
///
/// # Arguments
///
/// * `out` - its output: `MODE SHA STAGE<tab>PATH`, NUL-separated.
///
/// # Returns
///
/// The files, in git's order, without the [`excluded`] ones.
fn parse_ls_files(out: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in out.split('\0').filter(|e| !e.is_empty()) {
        let Some((meta, path)) = entry.split_once('\t') else {
            continue;
        };
        let p = PathBuf::from(path);
        // An unmerged file is listed once for each of its stages.
        if regular(meta.split(' ').next().unwrap_or_default())
            && !excluded(&p)
            && files.last() != Some(&p)
        {
            files.push(p);
        }
    }
    files
}

/// Picks the regular files out of `git diff --raw -z --no-renames`.
///
/// # Arguments
///
/// * `out` - its output: `:OLD NEW OLDSHA NEWSHA STATUS`, then the path,
///           NUL-separated.
///
/// # Returns
///
/// The files whose new mode is a regular file's, in git's order,
/// without the [`excluded`] ones.
fn parse_raw_diff(out: &str) -> Vec<PathBuf> {
    let mut parts = out.split('\0');
    let mut files = Vec::new();
    while let (Some(meta), Some(path)) = (parts.next(), parts.next()) {
        let new_mode = meta.split(' ').nth(1).unwrap_or_default();
        let p = PathBuf::from(path);
        if regular(new_mode) && !excluded(&p) {
            files.push(p);
        }
    }
    files
}

/// Lists the regular files git tracks in a directory and below.
///
/// # Arguments
///
/// * `dir` - the directory; empty for the current one.
///
/// # Returns
///
/// The files, relative to `dir`, without the [`excluded`] ones.
///
/// # Errors
///
/// [`Error::Git`] where git fails, such as outside a checkout.
pub fn tracked(dir: &Path) -> Result<Vec<PathBuf>, Error> {
    Ok(parse_ls_files(&text(git(dir, &["ls-files", "-z", "-s"])?)?))
}

/// Lists the regular files staged for the next commit, as added,
/// copied or modified (a renamed file counts as added), in a directory
/// and below.
///
/// # Arguments
///
/// * `dir` - the directory; empty for the current one.
///
/// # Returns
///
/// The files, relative to `dir`, without the [`excluded`] ones.
///
/// # Errors
///
/// [`Error::Git`] where git fails, such as outside a checkout.
pub fn staged(dir: &Path) -> Result<Vec<PathBuf>, Error> {
    let out = git(
        dir,
        &[
            "diff",
            "--cached",
            "--raw",
            "-z",
            "--no-renames",
            "--relative",
            "--diff-filter=ACM",
        ],
    )?;
    Ok(parse_raw_diff(&text(out)?))
}

/// Reads a file's staged contents: what the next commit would hold.
///
/// # Arguments
///
/// * `dir`  - the directory the path is relative to; empty for the
///            current one.
/// * `path` - the file.
///
/// # Returns
///
/// Its contents.
///
/// # Errors
///
/// [`Error::Git`] where git can't give them.
pub fn staged_contents(dir: &Path, path: &Path) -> Result<Vec<u8>, Error> {
    git(dir, &["show", &format!(":./{}", path.display())])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// License texts and anything under a skipped directory are left
    /// out; a file merely named like a skipped directory is not.
    #[test]
    fn leaves_out_licenses_and_vendored_trees() {
        for p in [
            "LICENSE",
            "LICENSE-MIT",
            "a/LICENSE-APACHE",
            "cfs/x.c",
            "a/fprime/b.cpp",
            "target/debug/x.rs",
            ".git/config",
        ] {
            assert!(excluded(Path::new(p)), "{p}");
        }
        for p in [
            "src/lib.rs",
            "docs/cfs",
            "docs/license.rst",
            "fprime.md",
            "LICENSE.md",
        ] {
            assert!(!excluded(Path::new(p)), "{p}");
        }
    }

    /// A walk lists files in sorted order, skips the skipped directories
    /// and license texts, and doesn't follow a link that would loop.
    #[test]
    fn walks_in_order_without_following_links() {
        let dir = std::env::temp_dir()
            .join(format!("tcs-copy-check-walk-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("b/target")).unwrap();
        fs::create_dir_all(dir.join("cfs")).unwrap();
        fs::write(dir.join("c.rst"), "").unwrap();
        fs::write(dir.join("a.rs"), "").unwrap();
        fs::write(dir.join("b/d.md"), "").unwrap();
        fs::write(dir.join("b/target/x"), "").unwrap();
        fs::write(dir.join("cfs/y.c"), "").unwrap();
        fs::write(dir.join("LICENSE-MIT"), "").unwrap();
        std::os::unix::fs::symlink(&dir, dir.join("b/loop")).unwrap();
        let got = named(std::slice::from_ref(&dir)).unwrap();
        let want: Vec<PathBuf> = ["a.rs", "b/d.md", "c.rst"]
            .iter()
            .map(|f| dir.join(f))
            .collect();
        assert_eq!(got, want);
        fs::remove_dir_all(&dir).unwrap();
    }

    /// A path that doesn't exist is refused, not passed over.
    #[test]
    fn refuses_a_missing_path() {
        let p = PathBuf::from("/nonexistent/tcs-copy-check");
        assert!(matches!(named(&[p]), Err(Error::Io { .. })));
    }

    /// Symbolic links and submodules aren't files to read: git lists
    /// them, and reading one as a file fails or reads only a path.
    #[test]
    fn git_lists_only_regular_files() {
        let ls = "100644 aaaa 0\tdocs/a.rst\0\
                  120000 bbbb 0\tlink\0\
                  160000 cccc 0\tsub\0\
                  100755 dddd 1\trun.sh\0\
                  100755 eeee 2\trun.sh\0\
                  100644 ffff 0\tLICENSE-MIT\0";
        assert_eq!(
            parse_ls_files(ls),
            vec![PathBuf::from("docs/a.rst"), PathBuf::from("run.sh")]
        );
        let raw = ":000000 100644 0000 aaaa A\0new.md\0\
                   :100644 120000 bbbb cccc M\0link\0\
                   :100644 100644 dddd eeee M\0src/x.rs\0";
        assert_eq!(
            parse_raw_diff(raw),
            vec![PathBuf::from("new.md"), PathBuf::from("src/x.rs")]
        );
    }

    /// In a checkout holding a link to a directory, the tracked and
    /// staged files are the regular files alone, and a staged file is
    /// read as staged, not as it is in the working tree.
    #[test]
    fn git_modes_skip_links_and_read_the_index() {
        let dir = std::env::temp_dir()
            .join(format!("tcs-copy-check-git-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("d")).unwrap();
        fs::write(dir.join("d/a.md"), "staged").unwrap();
        std::os::unix::fs::symlink("d", dir.join("link")).unwrap();
        let ok = Command::new("git")
            .arg("-C")
            .arg(&dir)
            .args(["init", "-q"])
            .status()
            .unwrap()
            .success()
            && Command::new("git")
                .arg("-C")
                .arg(&dir)
                .args(["add", "d/a.md", "link"])
                .status()
                .unwrap()
                .success();
        assert!(ok);
        fs::write(dir.join("d/a.md"), "changed").unwrap();
        let want = vec![PathBuf::from("d/a.md")];
        assert_eq!(tracked(&dir).unwrap(), want);
        assert_eq!(staged(&dir).unwrap(), want);
        assert_eq!(
            staged_contents(&dir, Path::new("d/a.md")).unwrap(),
            b"staged"
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    /// The @generated marker counts in the first five lines only, so a
    /// generator that writes it further down isn't taken for its
    /// output; a file under a Sphinx build is generated.
    #[test]
    fn knows_generated_files() {
        let p = Path::new("x.rs");
        assert!(generated(p, "// @generated by tcs-xtce\nfn f() {}"));
        assert!(!generated(p, "a\nb\nc\nd\ne\n\"// @generated\""));
        let dir = std::env::temp_dir()
            .join(format!("tcs-copy-check-gen-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("html/_sources")).unwrap();
        fs::write(dir.join("html/objects.inv"), "").unwrap();
        assert!(generated(&dir.join("html/_sources/a.rst.txt"), ""));
        assert!(!generated(&dir.join("book/a.rst"), ""));
        fs::remove_dir_all(&dir).unwrap();
    }
}
