//! tcs-copy-check: reports each passage of a TCS project's files that
//! shares eight or more words in a row with a third-party source. It
//! reads its arguments and runs the library, `tcs_copy_check`, which does
//! the work.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{ArgGroup, Parser};

use tcs_copy_check::{Error, Hit, RUN, files, references};

/// The most words of a shared run a report shows; the rest are counted.
const SHOWN: usize = 24;

/// The command line.
#[derive(Parser)]
#[command(
    version,
    about = "Report passages that share 8 or more words in a row with a \
             third-party source: the XTCE schemas' annotations, the XTCE \
             specifications and the CCSDS books in tcs-xtce's references.",
    group(ArgGroup::new("what").required(true)
        .args(["paths", "staged", "tracked"]))
)]
struct Args {
    /// The directory the PDFs' texts are cached in.
    #[arg(long, value_name = "DIR")]
    cache: PathBuf,
    /// The files and directories to check.
    #[arg(value_name = "PATH")]
    paths: Vec<PathBuf>,
    /// tcs-xtce's references directory, which holds the sources.
    #[arg(long, value_name = "DIR")]
    references: PathBuf,
    /// Check the files staged for the next commit, as staged.
    #[arg(long)]
    staged: bool,
    /// Check every file git tracks here and below.
    #[arg(long)]
    tracked: bool,
}

/// Writes one hit as `file:line: ...`, the run cut short where it is
/// long.
///
/// # Arguments
///
/// * `path` - the file the hit is in.
/// * `hit`  - the hit.
fn report(path: &Path, hit: &Hit) {
    let words: Vec<&str> = hit.run.split(' ').collect();
    let shown = if words.len() > SHOWN {
        format!(
            "{} ... ({} words in all)",
            words[..SHOWN].join(" "),
            words.len()
        )
    } else {
        hit.run.clone()
    };
    println!(
        "{}:{}: {} words in a row are the same as in {}: \"{}\"",
        path.display(),
        hit.line,
        words.len(),
        hit.source,
        shown
    );
}

/// Runs the check.
///
/// # Arguments
///
/// * `args` - the command line.
///
/// # Returns
///
/// How many passages were found.
///
/// # Errors
///
/// Whatever stops the check: a source missing, a file unreadable, git
/// failing.
fn run(args: &Args) -> Result<usize, Error> {
    let guard = references::load(&args.references, &args.cache)?;
    let list = if args.staged {
        files::staged(Path::new(""))?
    } else if args.tracked {
        files::tracked(Path::new(""))?
    } else {
        files::named(&args.paths)?
    };
    let mut found = 0;
    let mut not_text = 0;
    for p in &list {
        let bytes = if args.staged {
            files::staged_contents(Path::new(""), p)?
        } else {
            std::fs::read(p).map_err(|e| Error::Io {
                path: p.display().to_string(),
                message: e.to_string(),
            })?
        };
        let Ok(text) = String::from_utf8(bytes) else {
            not_text += 1;
            continue;
        };
        for h in guard.hits(&text) {
            report(p, &h);
            found += 1;
        }
    }
    if not_text > 0 {
        eprintln!(
            "tcs-copy-check: {not_text} of the {} files aren't UTF-8 text, \
             such as images and PDFs, and weren't read",
            list.len()
        );
    }
    Ok(found)
}

/// Reads the command line and runs the check.
///
/// # Returns
///
/// 0 where nothing was found, 1 where a passage was, 2 where the check
/// couldn't be made.
fn main() -> ExitCode {
    let args = Args::parse();
    match run(&args) {
        Ok(0) => ExitCode::SUCCESS,
        Ok(n) => {
            eprintln!(
                "tcs-copy-check: {n} passage(s) above share {RUN} or more \
                 words in a row with a third-party source. The TCS \
                 projects say things in their own words, never a \
                 source's: rewrite each passage in your own words from \
                 the facts it states. Changing a few words isn't enough, \
                 since the result is still derived from the source's \
                 text."
            );
            ExitCode::from(1)
        }
        Err(e) => {
            eprintln!("tcs-copy-check: {e}");
            ExitCode::from(2)
        }
    }
}
