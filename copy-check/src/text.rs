//! How a text is made ready for comparing: markup and addresses taken
//! out, the text split into words, and its cited quotations found.
//!
//! Everything taken out is replaced by spaces, line breaks kept, so that
//! line numbers in the result are the original's.

use std::ops::Range;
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

/// The start of a list item in reStructuredText or Markdown: a bullet
/// (`*`, `+` or `-`) or an enumerator (`1.`, `1)` or `#.`), then white
/// space.
static LIST_ITEM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:[*+-]|\d+[.)]|#\.)\s+\S").expect("LIST_ITEM is a regex")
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
/// A section number of three or more numeric parts joined by dots, such
/// as 4.3.2.2.5.4, is one word, the user's choice (2026-12-22): it names
/// one place, and as separate digits it would make a run of its own.
///
/// # Arguments
///
/// * `text` - the text.
///
/// # Returns
///
/// The words, in order.
pub fn words(text: &str) -> Vec<Word> {
    // The runs of letters and digits, each with its start, end and line.
    let mut runs: Vec<(usize, usize, usize)> = Vec::new();
    let mut line = 1;
    let mut start: Option<usize> = None;
    for (i, c) in text.char_indices().chain([(text.len(), '\n')]) {
        if c.is_alphanumeric() {
            start.get_or_insert(i);
            continue;
        }
        if let Some(s) = start.take() {
            runs.push((s, i, line));
        }
        if c == '\n' {
            line += 1;
        }
    }
    let digits = |r: &(usize, usize, usize)| {
        text[r.0..r.1].bytes().all(|b| b.is_ascii_digit())
    };
    let mut out = Vec::new();
    let mut i = 0;
    while i < runs.len() {
        // The runs of digits joined by single dots from here.
        let mut j = i;
        while j + 1 < runs.len()
            && digits(&runs[j])
            && digits(&runs[j + 1])
            && runs[j + 1].0 == runs[j].1 + 1
            && text.as_bytes()[runs[j].1] == b'.'
        {
            j += 1;
        }
        let take = if digits(&runs[i]) && j - i >= 2 { j } else { i };
        out.push(Word {
            word: text[runs[i].0..runs[take].1].to_lowercase(),
            line: runs[i].2,
            at: runs[i].0,
        });
        i = take + 1;
    }
    out
}

/// The byte offset at which each line of a text starts, and one past the
/// text's end.
///
/// # Arguments
///
/// * `text` - the text.
///
/// # Returns
///
/// The offsets, one more than the number of lines.
fn line_starts(text: &str) -> Vec<usize> {
    let mut v = vec![0];
    v.extend(text.match_indices('\n').map(|(i, _)| i + 1));
    v.push(text.len() + 1);
    v
}

/// Tells whether a line is a heading's adornment: one punctuation
/// character, repeated, as reStructuredText and Markdown underline a
/// heading.
///
/// # Arguments
///
/// * `line` - the line.
///
/// # Returns
///
/// The character, where it is one.
fn adornment(line: &str) -> Option<char> {
    let line = line.trim_end();
    let c = line.chars().next()?;
    (c.is_ascii_punctuation() && line.chars().all(|d| d == c)).then_some(c)
}

/// Finds the sections of a document by its headings: reStructuredText's
/// underlined (and perhaps overlined) titles, Markdown's setext and `#`
/// headings. A heading's level is the order in which its style first
/// appears, as reStructuredText ranks them; a section runs from its
/// heading to the next heading of the same or a higher level. The text
/// before the first heading is a section too.
///
/// # Arguments
///
/// * `text` - the document.
///
/// # Returns
///
/// The sections, as ranges of lines counted from 0; a section holds the
/// sections under it.
pub fn heading_sections(text: &str) -> Vec<Range<usize>> {
    let lines: Vec<&str> = text.split('\n').collect();
    // Each heading's first line and level.
    let mut heads: Vec<(usize, usize)> = Vec::new();
    let mut styles: Vec<String> = Vec::new();
    let mut level = |style: String| {
        styles.iter().position(|s| *s == style).unwrap_or_else(|| {
            styles.push(style);
            styles.len() - 1
        })
    };
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i];
        let hashes = l.chars().take_while(|&c| c == '#').count();
        if (1..=6).contains(&hashes) && l[hashes..].starts_with(' ') {
            heads.push((i, level(format!("#{hashes}"))));
            i += 1;
            continue;
        }
        let title = l.trim();
        let under = lines.get(i + 1).copied().and_then(adornment);
        if !title.is_empty()
            && !l.starts_with([' ', '\t'])
            && adornment(l).is_none()
            && let Some(c) = under
            && lines[i + 1].trim_end().chars().count()
                >= title.chars().count().min(3)
        {
            let over = i > 0 && adornment(lines[i - 1]) == Some(c);
            let first = if over { i - 1 } else { i };
            heads.push((first, level(format!("{c}{over}"))));
            i += 2;
            continue;
        }
        i += 1;
    }
    let mut out = Vec::new();
    let first = heads.first().map_or(lines.len(), |h| h.0);
    out.push(0..first);
    for (k, &(start, lv)) in heads.iter().enumerate() {
        let end = heads[k + 1..]
            .iter()
            .find(|h| h.1 <= lv)
            .map_or(lines.len(), |h| h.0);
        out.push(start..end);
    }
    out
}

/// Tells whether a text, outside some spans, names a source and a place
/// in it ([`SOURCE`] and [`LOCATOR`]).
///
/// # Arguments
///
/// * `text`  - the text.
/// * `range` - the part of it to look in, in bytes.
/// * `gaps`  - spans to leave out, in bytes, such as quotations.
///
/// # Returns
///
/// `true` where it does.
fn cites(text: &str, range: Range<usize>, gaps: &[Range<usize>]) -> bool {
    let mut around = text[range.clone()].to_string();
    for g in gaps {
        let (a, b) = (g.start.max(range.start), g.end.min(range.end));
        if a < b {
            around.replace_range(
                a - range.start..b - range.start,
                &" ".repeat(b - a),
            );
        }
    }
    SOURCE.is_match(&around) && LOCATOR.is_match(&around)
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
    /// Whether its paragraph or its section, outside its quotations,
    /// names a source and a place in it ([`SOURCE`] and [`LOCATOR`]).
    pub cited: bool,
}

/// The paragraphs of a text: runs of lines each holding something but
/// white space, so that a blank line, or a line of code between two comments,
/// ends one. In a document, a list item ([`LIST_ITEM`]) that follows an
/// item at the same indentation starts one too.
///
/// # Arguments
///
/// * `text`  - the text.
/// * `lists` - whether a list item starts a paragraph: true for a
///             document, false for comments, whose block comments start
///             every line with a `*`.
///
/// # Returns
///
/// Each paragraph's span, in bytes.
fn paragraphs(text: &str, lists: bool) -> Vec<Range<usize>> {
    let starts = line_starts(text);
    let mut out = Vec::new();
    let mut open: Option<usize> = None;
    // The indentation of the list item the open paragraph starts with.
    let mut list_indent: Option<usize> = None;
    for n in 0..starts.len() - 1 {
        let (a, b) = (starts[n], starts[n + 1] - 1);
        // Any mark fills a line: a line whose only text was markup, now
        // blanked, still holds the backticks around it.
        let filled = !text[a..b].trim().is_empty();
        let indent = text[a..b].len() - text[a..b].trim_start().len();
        let item = filled && lists && LIST_ITEM.is_match(&text[a..b]);
        // A list item ends the paragraph only where that paragraph is the
        // item before it, at the same indentation; elsewhere a line such
        // as "2) ..." or "+ ..." continues a sentence.
        if item
            && let Some(s) = open
            && list_indent == Some(indent)
        {
            out.push(s..a.saturating_sub(1));
            open = Some(a);
            continue;
        }
        if filled && open.is_none() {
            list_indent = item.then_some(indent);
        }
        match (filled, open) {
            (true, None) => open = Some(a),
            (false, Some(s)) => {
                out.push(s..a.saturating_sub(1));
                open = None;
            }
            _ => {}
        }
    }
    if let Some(s) = open {
        out.push(s..text.len());
    }
    out
}

/// Finds the inline code of a paragraph: text between runs of one or two
/// backticks of the same length, as reStructuredText's ``literal`` and
/// Markdown's `code`. A quotation mark or a star in code is code, not a
/// mark. Three or more backticks are a Markdown fence, whose text is
/// read as prose.
///
/// # Arguments
///
/// * `text` - the text.
/// * `para` - the paragraph's span, in bytes.
///
/// # Returns
///
/// Each code span, in bytes, its backticks included.
fn code_spans(text: &str, para: &Range<usize>) -> Vec<Range<usize>> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = para.start;
    while i < para.end {
        if b[i] != b'`' {
            i += 1;
            continue;
        }
        let mut n = 0;
        while i + n < para.end && b[i + n] == b'`' {
            n += 1;
        }
        // Three or more open a Markdown fence, a block whose quotations
        // are an example's, and so still quotations.
        if n > 2 {
            i += n;
            continue;
        }
        // The closing run: the next run of exactly n backticks.
        let mut j = i + n;
        let mut close = None;
        while j < para.end {
            if b[j] == b'`' {
                let mut m = 0;
                while j + m < para.end && b[j + m] == b'`' {
                    m += 1;
                }
                if m == n {
                    close = Some(j + m);
                    break;
                }
                j += m;
            } else {
                j += 1;
            }
        }
        match close {
            Some(end) => {
                out.push(i..end);
                i = end;
            }
            None => i += n,
        }
    }
    out
}

/// Finds the quotations of a text, paragraph by paragraph. In a
/// paragraph, a straight double quotation mark opens a quotation and the
/// next one closes it; a curly opening mark opens one and a curly
/// closing mark closes it; a mark in inline code ([`code_spans`]) is
/// none. A quotation still open at the paragraph's end is no quotation.
/// A quotation is cited where its paragraph, or the
/// section it is in, names a source and a place, outside the text's
/// quotations.
///
/// # Arguments
///
/// * `text`     - the text, already through [`strip`].
/// * `sections` - its sections, as ranges of lines counted from 0, such
///                as [`heading_sections`] gives or a file's comment
///                blocks; a quotation's section is the innermost one
///                holding the line it starts on.
/// * `lists`    - whether a list item starts a paragraph, as in a
///                document ([`paragraphs`]).
///
/// # Returns
///
/// The quotations, in order.
pub fn quotations(
    text: &str,
    sections: &[Range<usize>],
    lists: bool,
) -> Vec<Quotation> {
    let mut out: Vec<Quotation> = Vec::new();
    let paras = paragraphs(text, lists);
    for p in &paras {
        let code = code_spans(text, p);
        let mut open: Option<usize> = None;
        for (i, c) in text[p.clone()].char_indices() {
            let at = p.start + i;
            if code.iter().any(|r| r.contains(&at)) {
                continue;
            }
            match (c, open) {
                ('"', None) | ('“', None) => open = Some(at + c.len_utf8()),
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
    let gaps: Vec<Range<usize>> = out.iter().map(|q| q.start..q.end).collect();
    let starts = line_starts(text);
    let line_of = |at: usize| starts.partition_point(|&s| s <= at) - 1;
    for q in &mut out {
        let para = paras
            .iter()
            .find(|p| p.start <= q.start && q.start < p.end)
            .cloned()
            .unwrap_or(q.start..q.end);
        let line = line_of(q.start);
        let section = sections
            .iter()
            .filter(|r| r.contains(&line))
            .max_by_key(|r| r.start)
            .map(|r| {
                starts[r.start]
                    ..(starts[r.end.min(starts.len() - 1)] - 1).min(text.len())
            });
        q.cited = cites(text, para, &gaps)
            || section.is_some_and(|r| cites(text, r, &gaps));
    }
    out
}

/// Finds the spans a text sets in italics: Markdown's `*...*` and
/// `_..._`, which reStructuredText shares for `*...*`, within one
/// paragraph. A mark opens where it starts a word (after white space,
/// an opening bracket or quotation mark, or the paragraph's start) and
/// closes where it ends one; a doubled `**`, bold, is not italics.
///
/// # Arguments
///
/// * `text` - the text, already through [`strip`].
///
/// # Returns
///
/// Each span's contents, in bytes, inside the marks.
pub fn italics(text: &str) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    for p in paragraphs(text, false) {
        let chars: Vec<(usize, char)> = text[p.clone()]
            .char_indices()
            .map(|(i, c)| (p.start + i, c))
            .collect();
        let code = code_spans(text, &p);
        let mut open: Option<(char, usize)> = None;
        for k in 0..chars.len() {
            let (at, c) = chars[k];
            if (c != '*' && c != '_') || code.iter().any(|r| r.contains(&at)) {
                continue;
            }
            let prev = k.checked_sub(1).map(|j| chars[j].1);
            let next = chars.get(k + 1).map(|x| x.1);
            if prev == Some(c) || next == Some(c) {
                continue;
            }
            let starts_word = prev
                .is_none_or(|q| q.is_whitespace() || "([{\"'“‘-/".contains(q))
                && next.is_some_and(|n| !n.is_whitespace());
            let ends_word = prev.is_some_and(|q| !q.is_whitespace())
                && next.is_none_or(|n| !n.is_alphanumeric() && n != '_');
            match open {
                Some((m, s)) if m == c && ends_word => {
                    out.push(s..at);
                    open = None;
                }
                None if starts_word => open = Some((c, at + 1)),
                _ => {}
            }
        }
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
            let q = quotations(&strip(t), &[], true);
            assert_eq!(q.len(), 1, "{t}");
            assert_eq!(q[0].cited, cited, "{t}");
            assert_eq!(q[0].words, 2, "{t}");
        }
    }

    /// The words inside a quotation don't cite it: a source named only
    /// inside the marks is not a citation.
    #[test]
    fn a_quotation_does_not_cite_itself() {
        let q = quotations("as \"XTCE section 3 says\" here", &[], true);
        assert_eq!(q.len(), 1);
        assert!(!q[0].cited);
    }

    /// A quotation runs across lines of a paragraph, but one left open
    /// at a paragraph's end is dropped, and pairing starts again in the
    /// next paragraph.
    #[test]
    fn pairs_marks_within_a_paragraph() {
        let t = "a \"b\nc\" d \"e\n\nf \"g\" h";
        let q = quotations(t, &[], true);
        assert_eq!(q.len(), 2);
        assert_eq!(&t[q[0].start..q[0].end], "b\nc");
        assert_eq!(&t[q[1].start..q[1].end], "g");
    }

    /// A section number of three or more parts is one word; one of two
    /// parts, such as a version, is two, and a sentence's full stop is
    /// no part.
    #[test]
    fn dotted_section_numbers_are_one_word() {
        let w: Vec<String> = words("see 4.3.2.2.5.4. XTCE 1.2 and 3.3.1")
            .into_iter()
            .map(|w| w.word)
            .collect();
        assert_eq!(w, ["see", "4.3.2.2.5.4", "xtce", "1", "2", "and", "3.3.1"]);
    }

    /// Sections run from a heading to the next of the same or a higher
    /// level, in reStructuredText and Markdown alike.
    #[test]
    fn finds_sections_by_headings() {
        let rst = "intro\n\nTop\n===\n\na\n\nSub\n---\n\nb\n\nNext\n====\n";
        assert_eq!(heading_sections(rst), vec![0..2, 2..12, 7..12, 12..15]);
        let md = "# A\nx\n## B\ny\n# C\n";
        assert_eq!(heading_sections(md), vec![0..0, 0..4, 2..4, 4..6]);
    }

    /// A quotation is cited by its section where its paragraph names no
    /// source or place, as an issue paper cites in its list of
    /// locations under the same heading; another section's citation
    /// doesn't count.
    #[test]
    fn cites_by_the_section() {
        let t = "Issue\n=====\n\nIt says \"one two\".\n\nLocations:\n\n\
                 * XTCE 1.2 schema, line 40.\n\nOther\n=====\n\n\"three\"\n";
        let q = quotations(t, &heading_sections(t), true);
        assert_eq!(q.len(), 2);
        assert!(q[0].cited);
        assert!(!q[1].cited);
    }

    /// Italics are `*...*` or `_..._` around words; bold, a lone star
    /// and an underscore inside a name are not.
    #[test]
    fn finds_italics() {
        let t = "a *Title One* b **bold** c _Two_ d snake_case_name 2 * 3";
        let got: Vec<&str> = italics(t).into_iter().map(|r| &t[r]).collect();
        assert_eq!(got, ["Title One", "Two"]);
    }

    /// A quotation mark in inline code, ``"`` or `"`, opens no
    /// quotation, so the marks around it still pair.
    #[test]
    fn code_holds_no_quotation_marks() {
        let t = "``\"x\"`` is \"one two\" and `\"` then \"three\"";
        let got: Vec<&str> = quotations(t, &[], true)
            .into_iter()
            .map(|q| &t[q.start..q.end])
            .collect();
        assert_eq!(got, ["one two", "three"]);
    }

    /// In a document each list item is a paragraph, so a stray mark in
    /// one item doesn't pair with a mark in the next; in comments, a
    /// block comment's leading stars start none.
    #[test]
    fn list_items_are_paragraphs_in_documents() {
        let t = "* a 12\" b\n* XTCE, line 3: \"one two\"\n";
        let q = quotations(t, &[], true);
        assert_eq!(q.len(), 1);
        assert_eq!(&t[q[0].start..q[0].end], "one two");
        assert!(q[0].cited);
        let c = " * \"one\n * two\"\n";
        assert_eq!(quotations(c, &[], false).len(), 1);
    }

    /// A line that looks like a list item inside a paragraph, such as a
    /// sentence's "2) ..." or "+ ...", continues the paragraph.
    #[test]
    fn enumerators_inside_a_paragraph_continue_it() {
        let t = "* XTCE, p. 4: \"one is\n  2) two\n  + three\"\n* next\n";
        let q = quotations(t, &[], true);
        assert_eq!(q.len(), 1);
        assert!(q[0].cited);
        assert_eq!(q[0].words, 5);
    }

    /// A line left holding only the backticks around stripped markup
    /// stays in its paragraph, so its code span still closes there.
    #[test]
    fn stripped_markup_keeps_its_paragraph() {
        let t = strip(
            "``<a b=\"c\"\nd=\"e\"/>``; XTCE p. 4: \"one two\" and ``f=\"g\"``\n",
        );
        let q = quotations(&t, &[], true);
        assert_eq!(q.len(), 1);
        assert_eq!(&t[q[0].start..q[0].end], "one two");
    }

    /// A Markdown fence is no inline code: a quotation in it is one.
    #[test]
    fn fences_hold_quotations() {
        let t = "```rst\nXTCE p. 4: \"one two\"\n```\n";
        assert_eq!(quotations(t, &[], true).len(), 1);
    }
}
