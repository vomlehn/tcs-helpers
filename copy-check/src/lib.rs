//! The copy check of the TCS projects: text written for them is in their
//! own words, never a third-party source's, so a passage that shares a
//! run of [`RUN`] or more words with a source is reported.
//!
//! The sources are the XTCE schemas' annotations and the texts of the
//! XTCE specifications, the CCSDS books on XTCE and the Space Packet
//! Protocol ([`references`]). Words are compared as runs of letters and
//! digits, lower-cased, so that punctuation, case and line breaks don't
//! hide a copy.
//!
//! The types here hold only owned data, and are `Send` and `Sync`: a
//! [`Guard`] once loaded may be shared by threads that check files.

use std::collections::HashMap;
use std::fmt;

use roxmltree::Document;

pub mod files;
pub mod pdf;
pub mod references;

/// The fewest words in a row shared with a source that the check
/// reports.
///
/// Why 8: the check enforces the user's copyright rule, that the TCS
/// projects say things in their own words, never a source's, nor in a
/// close derivation of them. Eight is the user's choice (2026-12-19,
/// kept 2026-12-22): long enough that common phrases, which any two
/// texts on one subject share, don't trip it, and short enough to catch
/// a sentence copied, or copied with a word or two changed.
pub const RUN: usize = 8;

/// What went wrong in reading a source or a file to check.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// A file couldn't be read or written.
    Io {
        /// The file.
        path: String,
        /// What the system said.
        message: String,
    },
    /// git couldn't list the files to check.
    Git {
        /// The git command that was run.
        command: String,
        /// What git said, or why it couldn't be run.
        message: String,
    },
    /// pdftotext couldn't turn a PDF into text.
    Pdf {
        /// The PDF.
        path: String,
        /// What pdftotext said, or why it couldn't be run.
        message: String,
    },
    /// A source the check needs is missing.
    MissingSource {
        /// The file that should be there.
        path: String,
        /// How to get it.
        hint: String,
    },
    /// A schema whose annotations are a source isn't XML.
    Schema {
        /// The schema.
        path: String,
        /// What the XML reader said.
        message: String,
    },
}

impl fmt::Display for Error {
    /// Writes the error as a message for someone who may not know the
    /// check: what was found, where, and what to do.
    ///
    /// # Arguments
    ///
    /// * `f` - where to write it.
    ///
    /// # Returns
    ///
    /// Whether the writing succeeded.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io { path, message } => {
                write!(f, "can't read or write {path}: {message}")
            }
            Error::Git { command, message } => write!(
                f,
                "`{command}` failed, so the files to check aren't known: \
                 {message}; run the check from inside a git checkout"
            ),
            Error::Pdf { path, message } => write!(
                f,
                "can't turn {path} into text with pdftotext: {message}"
            ),
            Error::MissingSource { path, hint } => write!(
                f,
                "the source {path} is missing, and the check can't tell a \
                 copy from it without it: {hint}"
            ),
            Error::Schema { path, message } => write!(
                f,
                "{path} should be an XML Schema, whose annotations are a \
                 source, but it isn't XML: {message}"
            ),
        }
    }
}

impl std::error::Error for Error {}

/// One passage of a checked text that shares [`RUN`] or more words in a
/// row with a source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hit {
    /// The line of the text, counted from 1, its first shared word is on.
    pub line: usize,
    /// The shared words, lower-cased and joined by single spaces: the
    /// longest run around the passage, however much longer than [`RUN`].
    pub run: String,
    /// The name of a source the run's first [`RUN`] words are in, as
    /// given to [`Guard::add`].
    pub source: String,
}

/// Every run of [`RUN`] words the sources hold, and which source each is
/// from.
#[derive(Debug, Default)]
pub struct Guard {
    /// Each run, its words joined by single spaces, and the index in
    /// `sources` of the first source it was found in.
    runs: HashMap<String, usize>,
    /// The sources' names, in the order they were added.
    sources: Vec<String>,
}

/// Splits a text into words: runs of letters and digits, lower-cased,
/// each with the line, counted from 1, it is on.
///
/// # Arguments
///
/// * `text` - the text.
///
/// # Returns
///
/// The words and their lines, in order.
fn words(text: &str) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    for (n, line) in text.split('\n').enumerate() {
        for w in line.split(|c: char| !c.is_alphanumeric()) {
            if !w.is_empty() {
                out.push((w.to_lowercase(), n + 1));
            }
        }
    }
    out
}

/// Joins a window of words by single spaces.
///
/// # Arguments
///
/// * `w` - the words and their lines.
///
/// # Returns
///
/// The words alone, joined.
fn join(w: &[(String, usize)]) -> String {
    let v: Vec<&str> = w.iter().map(|(s, _)| s.as_str()).collect();
    v.join(" ")
}

impl Guard {
    /// Adds a source's text.
    ///
    /// # Arguments
    ///
    /// * `name` - the source's name, for messages, such as "the XTCE 1.3
    ///            specification (XTCE-1.3.pdf)".
    /// * `text` - its text.
    pub fn add(&mut self, name: &str, text: &str) {
        let index = self.sources.len();
        self.sources.push(name.to_string());
        for run in words(text).windows(RUN) {
            self.runs.entry(join(run)).or_insert(index);
        }
    }

    /// Adds the annotations of an XML Schema as a source: the text of
    /// each of its `documentation` elements.
    ///
    /// # Arguments
    ///
    /// * `name` - the source's name, for messages.
    /// * `text` - the schema's text.
    ///
    /// # Errors
    ///
    /// [`Error::Schema`], naming `name`, where the text isn't XML.
    pub fn add_schema(&mut self, name: &str, text: &str) -> Result<(), Error> {
        let doc = Document::parse(text).map_err(|e| Error::Schema {
            path: name.to_string(),
            message: e.to_string(),
        })?;
        let index = self.sources.len();
        self.sources.push(name.to_string());
        // Each annotation is added alone: the last words of one and the
        // first of the next are never in a row in the source.
        for n in doc
            .descendants()
            .filter(|n| n.tag_name().name() == "documentation")
        {
            let t: String = n.descendants().filter_map(|c| c.text()).collect();
            for run in words(&t).windows(RUN) {
                self.runs.entry(join(run)).or_insert(index);
            }
        }
        Ok(())
    }

    /// Tells whether the guard holds no run at all: no source was added,
    /// or none held [`RUN`] words.
    ///
    /// # Returns
    ///
    /// `true` where it holds none.
    pub fn is_empty(&self) -> bool {
        self.runs.is_empty()
    }

    /// Finds the first run of [`RUN`] words a text shares with a source.
    ///
    /// # Arguments
    ///
    /// * `text` - the text.
    ///
    /// # Returns
    ///
    /// The run, or `None` where the text shares none.
    pub fn copied(&self, text: &str) -> Option<String> {
        words(text)
            .windows(RUN)
            .map(join)
            .find(|r| self.runs.contains_key(r))
    }

    /// Finds every passage of a text that shares [`RUN`] or more words in
    /// a row with a source. Overlapping and adjoining shared runs are
    /// reported as one passage, the longest run they make together.
    ///
    /// # Arguments
    ///
    /// * `text` - the text.
    ///
    /// # Returns
    ///
    /// The passages, in the order they are in the text.
    pub fn hits(&self, text: &str) -> Vec<Hit> {
        let w = words(text);
        let mut out = Vec::new();
        let mut i = 0;
        while i + RUN <= w.len() {
            let Some(&src) = self.runs.get(&join(&w[i..i + RUN])) else {
                i += 1;
                continue;
            };
            // Extend while the next window is shared too.
            let mut end = i + RUN;
            while end < w.len()
                && self.runs.contains_key(&join(&w[end + 1 - RUN..=end]))
            {
                end += 1;
            }
            out.push(Hit {
                line: w[i].1,
                run: join(&w[i..end]),
                source: self.sources[src].clone(),
            });
            i = end;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Eight words in a row from a source are found, whatever their case
    /// and punctuation; seven are not, nor eight with one changed.
    #[test]
    fn finds_eight_words_in_a_row() {
        let mut g = Guard::default();
        g.add("fox", "The quick brown fox jumps over the lazy dog, twice.");
        assert_eq!(
            g.copied("Here: the QUICK brown fox; jumps over the lazy cat."),
            Some("the quick brown fox jumps over the lazy".into())
        );
        assert_eq!(g.copied("quick brown fox jumps over the lazy"), None);
        assert_eq!(g.copied("the quick brown fox leaps over the lazy"), None);
    }

    /// A schema's annotations are sources; its element names are not,
    /// and text that isn't XML is refused.
    #[test]
    fn reads_a_schemas_annotations() {
        let mut g = Guard::default();
        g.add_schema(
            "s.xsd",
            r#"<schema xmlns="http://www.w3.org/2001/XMLSchema">
            <annotation><documentation>One two three four five six seven
            eight nine.</documentation></annotation></schema>"#,
        )
        .unwrap();
        assert!(
            g.copied("two three four five six seven eight nine")
                .is_some()
        );
        assert!(
            g.copied("schema annotation documentation one two")
                .is_none()
        );
        assert!(matches!(
            g.add_schema("bad.xsd", "<unclosed>"),
            Err(Error::Schema { .. })
        ));
    }

    /// The last words of one annotation and the first of the next are
    /// not a run of the source, since the schema never has them in a
    /// row.
    #[test]
    fn annotations_are_not_joined() {
        let mut g = Guard::default();
        g.add_schema(
            "s.xsd",
            r#"<schema xmlns="http://www.w3.org/2001/XMLSchema">
            <annotation><documentation>a b c d e f</documentation>
            <documentation>g h i j k l</documentation></annotation>
            </schema>"#,
        )
        .unwrap();
        assert!(g.copied("c d e f g h i j").is_none());
    }

    /// Each passage is reported once, as its longest shared run, with
    /// the line it starts on and the source it is from.
    #[test]
    fn reports_each_passage_once_with_its_line() {
        let mut g = Guard::default();
        g.add("A", "zero one two three four five six seven eight nine");
        g.add("B", "alpha beta gamma delta epsilon zeta eta theta");
        let hits = g.hits(
            "intro\nsee zero one two three\nfour five six seven eight \
             nine end\nalpha beta gamma delta epsilon zeta eta theta",
        );
        assert_eq!(
            hits,
            vec![
                Hit {
                    line: 2,
                    run: "zero one two three four five six seven eight \
                          nine"
                        .into(),
                    source: "A".into(),
                },
                Hit {
                    line: 4,
                    run: "alpha beta gamma delta epsilon zeta eta theta".into(),
                    source: "B".into(),
                },
            ]
        );
    }

    /// A guard with nothing added says it is empty, so that a caller can
    /// refuse to check against no sources.
    #[test]
    fn empty_guard_says_so() {
        let mut g = Guard::default();
        assert!(g.is_empty());
        g.add("short", "too few words");
        assert!(g.is_empty());
        g.add("long", "one two three four five six seven eight");
        assert!(!g.is_empty());
    }

    /// A loaded guard can be shared by threads.
    #[test]
    fn guard_is_send_and_sync() {
        fn shareable<T: Send + Sync>() {}
        shareable::<Guard>();
        shareable::<Error>();
    }
}
