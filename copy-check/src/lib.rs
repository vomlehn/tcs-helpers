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

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;
use roxmltree::{Document, ParsingOptions};

pub mod files;
pub mod pdf;
pub mod prose;
pub mod references;
pub mod text;

use text::{
    QUOTATION_WORDS, Quotation, Word, heading_sections, italics, quotations,
    strip, words,
};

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

/// The names of the standards bodies the sources come from, each in
/// full and as its initials, alphabetical. A name is a fact, which any
/// text about XTCE may give: its words are left out of the comparison
/// as a fair quotation's are (the user's decision Q133, 2026-12-22).
/// This is a list of names, never of passages.
pub const STANDARDS_BODIES: [&str; 6] = [
    "CCSDS",
    "Consultative Committee for Space Data Systems",
    "OMG",
    "Object Management Group",
    "W3C",
    "World Wide Web Consortium",
];

/// Finds [`STANDARDS_BODIES`] in a text, case ignored, as whole words,
/// with any run of white space between their words.
static BODY: LazyLock<Regex> = LazyLock::new(|| {
    let names: Vec<String> = STANDARDS_BODIES
        .iter()
        .map(|n| {
            n.split(' ')
                .map(regex::escape)
                .collect::<Vec<_>>()
                .join(r"\s+")
        })
        .collect();
    Regex::new(&format!(r"(?i)\b(?:{})\b", names.join("|")))
        .expect("BODY is a regex")
});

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

/// Whether a passage found is in a quotation, and of what kind.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Quoted {
    /// It is not all inside one quotation.
    No,
    /// It is in a quotation with no citation beside it: no source and
    /// place named in its paragraph.
    Uncited,
    /// It is in a cited quotation of more than
    /// [`text::QUOTATION_WORDS`] words, this many.
    TooLong(usize),
}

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
    /// Whether the passage is in a quotation.
    pub quoted: Quoted,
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
    /// The words of the names an XTCE schema defines: its elements',
    /// attributes', types' and groups' names and its enumeration values,
    /// lower-cased. A run made only of them states facts of the schema,
    /// not its prose (the user's decision of 2026-12-22).
    names: HashSet<String>,
}

/// How a text checked is laid out, for finding the section a quotation
/// is in.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum Layout<'a> {
    /// A document: its sections are found by its headings
    /// ([`text::heading_sections`]).
    Document,
    /// Comments taken out of code: each comment block, a range of lines
    /// counted from 0, is a section.
    Blocks(&'a [Range<usize>]),
}

/// Joins a window of words by single spaces.
///
/// # Arguments
///
/// * `w` - the words.
///
/// # Returns
///
/// The words alone, joined.
fn join(w: &[Word]) -> String {
    let v: Vec<&str> = w.iter().map(|w| w.word.as_str()).collect();
    v.join(" ")
}

impl Guard {
    /// Adds the runs of a text to a source already named.
    ///
    /// # Arguments
    ///
    /// * `index` - the source's index in `sources`.
    /// * `text`  - the text, markup and addresses still in it.
    fn add_runs(&mut self, index: usize, text: &str) {
        for run in words(&strip(text)).windows(RUN) {
            self.runs.entry(join(run)).or_insert(index);
        }
    }

    /// Adds a source's text. XML markup and addresses in it are not
    /// words of the source ([`text::strip`]).
    ///
    /// # Arguments
    ///
    /// * `name` - the source's name, for messages, such as "the XTCE 1.3
    ///            specification (XTCE-1.3.pdf)".
    /// * `text` - its text.
    pub fn add(&mut self, name: &str, text: &str) {
        let index = self.sources.len();
        self.sources.push(name.to_string());
        self.add_runs(index, text);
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
        // W3C's xml.xsd starts with a document type declaration, which
        // roxmltree reads only when allowed; it never fetches anything.
        let opts = ParsingOptions {
            allow_dtd: true,
            ..ParsingOptions::default()
        };
        let doc = Document::parse_with_options(text, opts).map_err(|e| {
            Error::Schema {
                path: name.to_string(),
                message: e.to_string(),
            }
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
            self.add_runs(index, &t);
        }
        Ok(())
    }

    /// Adds the names an XTCE schema defines: the `name` of each element,
    /// attribute, type and group it declares, and the `value` of each
    /// enumeration. A run made only of their words is not reported.
    ///
    /// # Arguments
    ///
    /// * `name` - the schema's name, for messages.
    /// * `text` - the schema's text.
    ///
    /// # Errors
    ///
    /// [`Error::Schema`], naming `name`, where the text isn't XML.
    pub fn add_names(&mut self, name: &str, text: &str) -> Result<(), Error> {
        let doc = Document::parse(text).map_err(|e| Error::Schema {
            path: name.to_string(),
            message: e.to_string(),
        })?;
        for n in doc.descendants().filter(|n| n.is_element()) {
            let attr = match n.tag_name().name() {
                "attribute" | "attributeGroup" | "complexType" | "element"
                | "group" | "simpleType" => "name",
                "enumeration" => "value",
                _ => continue,
            };
            if let Some(v) = n.attribute(attr) {
                self.names.extend(words(v).into_iter().map(|w| w.word));
            }
        }
        Ok(())
    }

    /// Tells whether a marked span of a text is a title: every word of
    /// four or more letters in it starts with a capital or a digit, or is
    /// a name an XTCE schema defines, and no sentence ends in it (no `.`,
    /// `!` or `?` before white space or its end). A title, so marked,
    /// passes at any length (the user's decision of 2026-12-22).
    ///
    /// # Arguments
    ///
    /// * `span` - the span's text, without its marks.
    ///
    /// # Returns
    ///
    /// `true` where it is a title.
    fn title(&self, span: &str) -> bool {
        let tokens: Vec<&str> = span
            .split(|c: char| !c.is_alphanumeric())
            .filter(|t| !t.is_empty())
            .collect();
        let sentence_end = span.char_indices().any(|(i, c)| {
            matches!(c, '.' | '!' | '?')
                && span[i + 1..].chars().next().is_none_or(char::is_whitespace)
        });
        !tokens.is_empty()
            && !sentence_end
            && tokens.iter().all(|t| {
                t.chars().count() < 4
                    || t.chars()
                        .next()
                        .is_some_and(|c| c.is_uppercase() || c.is_numeric())
                    || self.names.contains(&t.to_lowercase())
            })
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

    /// Finds the first passage of a text that [`Guard::hits`] reports.
    ///
    /// # Arguments
    ///
    /// * `text` - the text.
    ///
    /// # Returns
    ///
    /// The passage's shared run, or `None` where there is none.
    pub fn copied(&self, text: &str) -> Option<String> {
        self.hits(text).into_iter().next().map(|h| h.run)
    }

    /// Finds every passage of a text that shares [`RUN`] or more words in
    /// a row with a source. XML markup and addresses are taken out first
    /// ([`text::strip`]). Overlapping and adjoining shared runs make one
    /// passage, the longest run they make together. The words of a
    /// cited quotation of at most [`text::QUOTATION_WORDS`] words, a fair
    /// one ([`text::quotations`]), and of a title marked by quotation
    /// marks or italics, are not compared, and no run is made across one:
    /// the text before it and the text after it are each checked alone.
    /// A run made only of the XTCE schemas' names ([`Guard::add_names`])
    /// is not reported. The text is taken for a document, whose sections
    /// are found by its headings.
    ///
    /// # Arguments
    ///
    /// * `text` - the text.
    ///
    /// # Returns
    ///
    /// The passages, in the order they are in the text.
    pub fn hits(&self, text: &str) -> Vec<Hit> {
        self.hits_laid_out(text, Layout::Document)
    }

    /// Finds every passage of a text that shares [`RUN`] or more words in
    /// a row with a source, as [`Guard::hits`] does, the text being laid
    /// out as given.
    ///
    /// # Arguments
    ///
    /// * `text`   - the text.
    /// * `layout` - how it is laid out, for finding a quotation's section.
    ///
    /// # Returns
    ///
    /// The passages, in the order they are in the text.
    pub fn hits_laid_out(&self, text: &str, layout: Layout<'_>) -> Vec<Hit> {
        let stripped = strip(text);
        let sections = match layout {
            Layout::Document => heading_sections(&stripped),
            Layout::Blocks(b) => b.to_vec(),
        };
        let lists = matches!(layout, Layout::Document);
        let quotes = quotations(&stripped, &sections, lists);
        // The spans whose words are left out: fair quotations, and
        // titles marked by quotation marks or italics.
        let mut left_out: Vec<Range<usize>> = quotes
            .iter()
            .filter(|q| {
                (q.cited && q.words <= QUOTATION_WORDS)
                    || self.title(&stripped[q.start..q.end])
            })
            .map(|q| q.start..q.end)
            .collect();
        left_out.extend(
            italics(&stripped)
                .into_iter()
                .filter(|r| self.title(&stripped[r.clone()])),
        );
        left_out.extend(BODY.find_iter(&stripped).map(|m| m.range()));
        // The comment block each word is in, for code: a run never
        // crosses from one comment to the next (Q133).
        let block = |w: &Word| match layout {
            Layout::Document => None,
            Layout::Blocks(b) => {
                b.iter().position(|r| r.contains(&(w.line - 1)))
            }
        };
        // The text on each side of a span left out, or of a comment's
        // end, is checked on its own, never as one run with the other
        // side.
        let mut out = Vec::new();
        let mut chunk: Vec<Word> = Vec::new();
        for w in words(&stripped) {
            if chunk.last().is_some_and(|l| block(l) != block(&w)) {
                self.hits_in(&chunk, &quotes, &mut out);
                chunk.clear();
            }
            if left_out.iter().any(|r| r.contains(&w.at)) {
                if !chunk.is_empty() {
                    self.hits_in(&chunk, &quotes, &mut out);
                    chunk.clear();
                }
            } else {
                chunk.push(w);
            }
        }
        self.hits_in(&chunk, &quotes, &mut out);
        out
    }

    /// Finds the passages of a run of words, none of them in a fair
    /// quotation, that share [`RUN`] or more words with a source.
    ///
    /// # Arguments
    ///
    /// * `w`      - the words.
    /// * `quotes` - the text's quotations, to say whether a passage is
    ///              in one.
    /// * `out`    - where to add the passages found.
    fn hits_in(&self, w: &[Word], quotes: &[Quotation], out: &mut Vec<Hit>) {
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
            // A run made only of the schemas' names states facts.
            if w[i..end].iter().all(|x| self.names.contains(&x.word)) {
                i = end;
                continue;
            }
            let (first, last) = (w[i].at, w[end - 1].at);
            let quoted = match quotes
                .iter()
                .find(|q| q.start <= first && last < q.end)
            {
                None => Quoted::No,
                Some(q) if !q.cited => Quoted::Uncited,
                Some(q) => Quoted::TooLong(q.words),
            };
            out.push(Hit {
                line: w[i].line,
                run: join(&w[i..end]),
                source: self.sources[src].clone(),
                quoted,
            });
            i = end;
        }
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
                    quoted: Quoted::No,
                },
                Hit {
                    line: 4,
                    run: "alpha beta gamma delta epsilon zeta eta theta".into(),
                    source: "B".into(),
                    quoted: Quoted::No,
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

    /// XML markup and addresses are in neither the sources nor the text
    /// checked, so a namespace shared with a source's example is no
    /// copy.
    #[test]
    fn markup_and_addresses_are_not_words() {
        let mut g = Guard::default();
        g.add(
            "ex",
            "<SpaceSystem xmlns:xtce=\"http://www.omg.org/spec/XTCE/20180204\" \
             xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">",
        );
        assert!(g.is_empty());
        let mut g = Guard::default();
        g.add("src", "one two three four five six seven eight");
        assert!(
            g.copied(
                "one two <b>three</b> four five https://x.org six \
                      seven eight"
            )
            .is_some()
        );
    }

    /// A passage in a cited quotation of at most 40 words passes; in a
    /// longer cited one, or an uncited one, it is reported, saying so.
    #[test]
    fn cited_short_quotations_pass() {
        let src = "one two three four five six seven eight";
        let mut g = Guard::default();
        g.add("src", src);
        assert!(
            g.hits(&format!("XTCE 1.2, section 4.1.2: \"{src}\""))
                .is_empty()
        );
        let long = format!("{src}{}", " more".repeat(QUOTATION_WORDS));
        let h = g.hits(&format!("XTCE 1.2, section 4.1.2: \"{long}\""));
        assert_eq!(h[0].quoted, Quoted::TooLong(QUOTATION_WORDS + 8));
        let h = g.hits(&format!("XTCE says \"{src}\""));
        assert_eq!(h[0].quoted, Quoted::Uncited);
        let h = g.hits(&format!("XTCE 1.2, section 4.1.2: \"one\" {src}"));
        assert_eq!(h[0].quoted, Quoted::No);
    }

    /// A schema with a document type declaration, as W3C's xml.xsd has,
    /// is read.
    #[test]
    fn reads_a_schema_with_a_doctype() {
        let mut g = Guard::default();
        g.add_schema(
            "xml.xsd",
            r#"<?xml version="1.0"?>
            <!DOCTYPE xs:schema [ <!ELEMENT x ANY> ]>
            <xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
            <xs:annotation><xs:documentation>one two three four five six
            seven eight</xs:documentation></xs:annotation></xs:schema>"#,
        )
        .unwrap();
        assert!(!g.is_empty());
    }

    /// Words just outside a fair quotation don't join its words to make
    /// a run: the two words before it and the six after are each too
    /// few; but eight unquoted words after one are still found.
    #[test]
    fn fair_quotations_split_runs() {
        let src = "a b c d e f g h i j k l m n o p";
        let mut g = Guard::default();
        g.add("src", src);
        let cite = "XTCE 1.2, section 4.1.2:";
        assert!(
            g.hits(&format!("{cite} a b \"c d e\" f g h i j k"))
                .is_empty()
        );
        let h = g.hits(&format!("{cite} \"a b\" c d e f g h i j"));
        assert_eq!(h.len(), 1);
        assert_eq!(h[0].run, "c d e f g h i j");
    }

    /// The schema used by the tests below: an element, an attribute and
    /// two enumeration values.
    const NAMES: &str = r#"<schema xmlns="http://www.w3.org/2001/XMLSchema">
        <element name="ByteOrder"/><attribute name="sizeInBits"/>
        <simpleType name="LevelType"><restriction base="string">
        <enumeration value="normal"/><enumeration value="watch"/>
        <enumeration value="warning"/><enumeration value="distress"/>
        <enumeration value="critical"/><enumeration value="severe"/>
        </restriction></simpleType></schema>"#;

    /// A run made only of the schemas' names, such as a list of
    /// enumeration values, is a fact and not reported; one word of prose
    /// in it makes it a copy again.
    #[test]
    fn runs_of_schema_names_pass() {
        let mut g = Guard::default();
        g.add_names("n.xsd", NAMES).unwrap();
        g.add(
            "src",
            "normal watch warning distress critical severe levelType \
             sizeInBits and so on",
        );
        assert!(
            g.hits(
                "normal, watch, warning, distress, critical, severe, \
                    LevelType, sizeInBits"
            )
            .is_empty()
        );
        assert_eq!(
            g.hits(
                "watch warning distress critical severe levelType \
                    sizeInBits and"
            )
            .len(),
            1
        );
    }

    /// A title marked by italics or quotation marks passes at any length
    /// and with no place cited; a lower-case passage so marked, or one
    /// holding a sentence's end, is no title.
    #[test]
    fn marked_titles_pass() {
        let title = "XML Telemetric and Command Exchange Element Description \
                     Informational Report Green Book Issue";
        let mut g = Guard::default();
        g.add("src", title);
        g.add("src2", "one two three four five six seven eight. nine");
        assert!(g.hits(&format!("OMG, *{title}*, 2018")).is_empty());
        assert!(g.hits(&format!("OMG, \"{title}\", 2018")).is_empty());
        assert_eq!(g.hits(title).len(), 1);
        let lower = "*one two three four five six seven eight. nine*";
        assert_eq!(g.hits(lower).len(), 1);
    }

    /// A dotted section number is one word, so a citation of a section
    /// and its title is too short to be a run.
    #[test]
    fn section_numbers_are_one_word() {
        let mut g = Guard::default();
        g.add("src", "4.3.2.2.5.4 ByteOrder Attribute The byte order");
        assert!(g.hits("see 4.3.2.2.5.4 ByteOrder attribute").is_empty());
    }

    /// A run never crosses from one comment block to the next, even
    /// where the code between them has no words.
    #[test]
    fn runs_end_at_a_comment() {
        let mut g = Guard::default();
        g.add("src", "one two three four five six seven eight nine");
        let text = "one two three four\n\nfive six seven eight\n";
        let one: Vec<Range<usize>> = std::iter::once(0..3).collect();
        assert_eq!(g.hits_laid_out(text, Layout::Blocks(&one)).len(), 1);
        assert!(
            g.hits_laid_out(text, Layout::Blocks(&[0..1, 2..3]))
                .is_empty()
        );
    }

    /// The standards bodies' names are facts: a run through one is no
    /// copy, but the same words around another phrase are.
    #[test]
    fn standards_bodies_are_names() {
        let mut g = Guard::default();
        g.add(
            "src",
            "by the Consultative Committee for Space Data Systems (CCSDS) \
             in its books",
        );
        assert!(
            g.hits(
                "the consultative committee for\nspace data systems (CCSDS)"
            )
            .is_empty()
        );
        g.add("src2", "a b c d e f g h");
        assert_eq!(g.hits("a b c d e f g h").len(), 1);
    }
}
