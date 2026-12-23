//! How a text is made ready for comparing: markup and addresses taken
//! out, the text split into words, and its cited quotations found.
//!
//! Everything taken out is replaced by spaces, line breaks kept, so that
//! line numbers in the result are the original's.

use std::sync::LazyLock;

use regex::Regex;

/// The most words a cited quotation may have and still not be reported:
/// the user's choice (2026-12-22). A quotation is fair where it is
/// itself the point, as a review quotes the text it reviews, and a
/// sentence or two is enough for that; a longer one is reported, to be
/// shortened or put in the project's own words.
pub const QUOTATION_WORDS: usize = 40;

/// An XML tag, comment, declaration or processing instruction: `<`, then
/// a letter, `/`, `?` or `!`, then anything but `<` and `>`, then `>`,
/// at most 2000 characters in all so that a stray `<` can't take a page
/// with it. A line break inside is allowed, as a tag's attributes are
/// often on several lines.
static TAG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"<[A-Za-z/?!][^<>]{0,2000}>").expect("TAG is a regex")
});

/// An address: a URI with a scheme and `//`, such as `https://...`, a
/// `www.` name, or a `urn:`, up to the next white space, quotation mark
/// or angle bracket.
static URI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)\b(?:[a-z][a-z0-9+.-]*://|www\.|urn:)[^\s"'<>“”]*"#)
        .expect("URI is a regex")
});

/// A source's name, beside a quotation: XTCE, CCSDS or a CCSDS book's
/// number such as 660.1-G-2, the Green Book or its title, the Element
/// Description, or W3C's xml.xsd.
static SOURCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)\bxtce\b|\bccsds\b|\b\d{3}\.\d-[bgm]-\d\b",
        r"|\bgreen book\b|\belement description\b|\bxml\.xsd\b",
        r"|\bw3c\b",
    ))
    .expect("SOURCE is a regex")
});

/// A place in a source, beside a quotation: a section ("section 3.3",
/// "§3.3" or a number of three or more parts such as 3.3.1), a page
/// ("p. 3-2", "pp. 4", "page 12"), a line ("line 687", "lines 687 and
/// 689"), a table, a figure or an annex.
static LOCATOR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)\bsections?\s+\d|§\s*\d|\b\d+\.\d+\.\d+",
        r"|\bpp?\.\s*[A-Z0-9]|\bpages?\s+\d|\blines?\s+\d",
        r"|\btables?\s+\d|\bfigures?\s+\d|\bannex\s+[A-Z]\b",
    ))
    .expect("LOCATOR is a regex")
});

/// Replaces every match of a pattern by spaces, keeping line breaks.
///
/// # Arguments
///
/// * `text` - the text.
/// * `re`   - the pattern.
///
/// # Returns
///
/// The text with each match blanked.
fn blank(text: &str, re: &Regex) -> String {
    re.replace_all(text, |c: &regex::Captures<'_>| {
        c[0].chars()
            .map(|ch| if ch == '\n' { '\n' } else { ' ' })
            .collect::<String>()
    })
    .into_owned()
}

/// Takes XML markup and addresses out of a text: they are names and
/// syntax that any text about XTCE shares, not words of its own.
///
/// # Arguments
///
/// * `text` - the text.
///
/// # Returns
///
/// The text with tags, XML comments and addresses replaced by spaces,
/// line breaks kept.
pub fn strip(text: &str) -> String {
    blank(&blank(text, &TAG), &URI)
}

/// One word of a text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Word {
    /// The word, lower-cased.
    pub word: String,
    /// The line it is on, counted from 1.
    pub line: usize,
    /// Where it starts in the text, in bytes.
    pub at: usize,
}

/// Splits a text into words: runs of letters and digits, lower-cased.
///
/// # Arguments
///
/// * `text` - the text.
///
/// # Returns
///
/// The words, in order.
pub fn words(text: &str) -> Vec<Word> {
    let mut out = Vec::new();
    let mut line = 1;
    let mut start: Option<usize> = None;
    for (i, c) in text.char_indices().chain([(text.len(), '\n')]) {
        if c.is_alphanumeric() {
            start.get_or_insert(i);
            continue;
        }
        if let Some(s) = start.take() {
            out.push(Word {
                word: text[s..i].to_lowercase(),
                line,
                at: s,
            });
        }
        if c == '\n' {
            line += 1;
        }
    }
    out
}

/// A quotation in a text: words between quotation marks.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Quotation {
    /// Where its words start, in bytes, just after the opening mark.
    pub start: usize,
    /// Where they end, in bytes, at the closing mark.
    pub end: usize,
    /// How many words it has.
    pub words: usize,
    /// Whether its paragraph, outside its quotations, names a source and
    /// a place in it ([`SOURCE`] and [`LOCATOR`]).
    pub cited: bool,
}

/// Finds the quotations of a text, paragraph by paragraph. A paragraph
/// is a run of lines each holding a letter or digit, so a blank line,
/// or a line of code between two comments, ends one. In a paragraph, a
/// straight double quotation mark opens a quotation and the next one
/// closes it; a curly opening mark opens one and a curly closing mark
/// closes it. A quotation still open at the paragraph's end is no
/// quotation.
///
/// # Arguments
///
/// * `text` - the text, already through [`strip`].
///
/// # Returns
///
/// The quotations, in order.
pub fn quotations(text: &str) -> Vec<Quotation> {
    let mut out = Vec::new();
    let mut para_start = 0;
    let mut pos = 0;
    let mut first = out.len();
    let mut open: Option<usize> = None;
    let lines: Vec<&str> = text.split('\n').collect();
    let count = lines.len();
    for (n, line) in lines.into_iter().enumerate() {
        let filled = line.chars().any(char::is_alphanumeric);
        if filled {
            for (i, c) in line.char_indices() {
                let at = pos + i;
                match (c, open) {
                    ('"', None) | ('“', None) => {
                        open = Some(at + c.len_utf8())
                    }
                    ('"', Some(s)) | ('”', Some(s)) => {
                        out.push(Quotation {
                            start: s,
                            end: at,
                            words: words(&text[s..at]).len(),
                            cited: false,
                        });
                        open = None;
                    }
                    _ => {}
                }
            }
        }
        let end = pos + line.len();
        if !filled || n + 1 == count {
            // The paragraph ends: cite its quotations by what is around
            // them, and drop a quotation still open.
            open = None;
            let mut around = text[para_start..end].to_string();
            for q in &out[first..] {
                around.replace_range(
                    q.start - para_start..q.end - para_start,
                    &" ".repeat(q.end - q.start),
                );
            }
            let cited = SOURCE.is_match(&around) && LOCATOR.is_match(&around);
            for q in &mut out[first..] {
                q.cited = cited;
            }
            first = out.len();
            para_start = end + 1;
        }
        pos = end + 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tags, XML comments and addresses are blanked, keeping lines; a
    /// lone "<" in prose is not a tag.
    #[test]
    fn strips_markup_and_addresses() {
        let t = "a <xtce:Parameter\n name=\"x\"/> b <!-- c --> d\n\
                 see https://www.omg.org/spec/XTCE/ and www.w3.org e\n\
                 1 < 2 and urn:x:y f";
        let s = strip(t);
        assert_eq!(s.lines().count(), t.lines().count());
        let w: Vec<String> = words(&s).into_iter().map(|w| w.word).collect();
        assert_eq!(w, ["a", "b", "d", "see", "and", "e", "1", "2", "and", "f"]);
    }

    /// Words carry their lines and byte offsets.
    #[test]
    fn words_carry_lines_and_offsets() {
        assert_eq!(
            words("Ab, c\n\nD"),
            vec![
                Word {
                    word: "ab".into(),
                    line: 1,
                    at: 0
                },
                Word {
                    word: "c".into(),
                    line: 1,
                    at: 4
                },
                Word {
                    word: "d".into(),
                    line: 3,
                    at: 7
                },
            ]
        );
    }

    /// A quotation is cited where its paragraph names a source and a
    /// place, as tcs-xtce's issue papers do; a source alone, a place
    /// alone, or a citation in another paragraph is not enough.
    #[test]
    fn cites_by_source_and_place_in_the_paragraph() {
        let cases = [
            ("* 660.1-G-2: 3.3.1, p. 3-2: \"one two\"", true),
            ("XTCE 1.3 schema (lines 687 and 689):\n\"one two\"", true),
            ("XTCE 1.3 says \"one two\"", false),
            ("Section 3.3 says \"one two\"", false),
            ("XTCE 1.2, section 4:\n\n\"one two\"", false),
            ("The Green Book, §4.3: “one two”", true),
            ("is \"one two\" (Element Description, 4.4.5.2.3.4)", true),
        ];
        for (t, cited) in cases {
            let q = quotations(&strip(t));
            assert_eq!(q.len(), 1, "{t}");
            assert_eq!(q[0].cited, cited, "{t}");
            assert_eq!(q[0].words, 2, "{t}");
        }
    }

    /// The words inside a quotation don't cite it: a source named only
    /// inside the marks is not a citation.
    #[test]
    fn a_quotation_does_not_cite_itself() {
        let q = quotations("as \"XTCE section 3 says\" here");
        assert_eq!(q.len(), 1);
        assert!(!q[0].cited);
    }

    /// A quotation runs across lines of a paragraph, but one left open
    /// at a paragraph's end is dropped, and pairing starts again in the
    /// next paragraph.
    #[test]
    fn pairs_marks_within_a_paragraph() {
        let t = "a \"b\nc\" d \"e\n\nf \"g\" h";
        let q = quotations(t);
        assert_eq!(q.len(), 2);
        assert_eq!(&t[q[0].start..q[0].end], "b\nc");
        assert_eq!(&t[q[1].start..q[1].end], "g");
    }
}
