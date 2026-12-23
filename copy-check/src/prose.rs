//! Which files the check reads, and which part of each: the prose.
//!
//! Documents (reStructuredText, Markdown, plain text) are prose
//! throughout. In code, only comments are prose, found by the language's
//! own comment syntax, so that names and string literals aren't read;
//! Python's docstrings, its documentation comments, count as comments.
//! XML documents (XTCE, tcspecial's .xtcs, schemas, SVG, HTML) and data
//! files aren't read at all: their words are names and values, not
//! prose. [`kind`] says which kind a file is, and [`extract`] keeps its
//! prose, putting spaces in place of everything else, line breaks kept.

use std::ops::Range;
use std::path::Path;

/// A kind of file the check reads, by how its prose is found.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Kind {
    /// C, C++, Java and Slint: `//` and `/* */` comments, strings in
    /// `"`, characters in `'`, C++'s raw strings `R"x(...)x"`.
    CLike,
    /// CSS: `/* */` comments only, strings in `"` and `'`.
    Css,
    /// expectb scripts: `#` comments, strings in `"` and `'`.
    Expectb,
    /// JavaScript: as [`Kind::CLike`], with template strings in `` ` ``.
    JavaScript,
    /// Makefiles: `#` comments, but recipe lines, which start with a tab,
    /// are shell.
    Make,
    /// reStructuredText, Markdown and plain text: all prose.
    Prose,
    /// Python: `#` comments and docstrings; other strings aren't read.
    Python,
    /// Ruby: `#` comments and `=begin`/`=end` blocks.
    Ruby,
    /// Rust: `//` and nested `/* */` comments, doc comments among them;
    /// strings, raw strings and characters aren't read.
    Rust,
    /// Shell scripts, RPM specs and container files: `#` comments where
    /// a word starts; quoted strings and here-documents aren't read.
    Shell,
    /// TOML: `#` comments; strings of all four kinds aren't read.
    Toml,
    /// YAML: `#` comments after white space; quoted scalars and block
    /// scalars aren't read.
    Yaml,
}

/// The kind of a file named by its interpreter on a `#!` line, or by a
/// `# shellcheck shell=` directive on its first line.
///
/// # Arguments
///
/// * `text` - the file's text.
///
/// # Returns
///
/// The kind, or `None` where the first line names no interpreter the
/// check knows.
fn shebang(text: &str) -> Option<Kind> {
    let first = text.lines().next()?;
    // A shell library, sourced rather than run, names its shell to
    // shellcheck instead.
    if let Some(sh) = first.strip_prefix("# shellcheck shell=") {
        return matches!(sh.trim(), "bash" | "dash" | "ksh" | "sh")
            .then_some(Kind::Shell);
    }
    let line = first.strip_prefix("#!")?;
    let mut parts = line.split_whitespace();
    let mut prog = parts.next()?.rsplit('/').next()?;
    if prog == "env" {
        prog = parts.find(|p| !p.starts_with('-'))?;
    }
    let prog = prog.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    match prog {
        "bash" | "dash" | "ksh" | "sh" | "zsh" => Some(Kind::Shell),
        "make" => Some(Kind::Make),
        "python" => Some(Kind::Python),
        "ruby" => Some(Kind::Ruby),
        _ => None,
    }
}

/// Says which kind a file is, by its name, and by its `#!` line where
/// the name has no extension. A name ending in `.in`, a template, is
/// judged by the name without it.
///
/// # Arguments
///
/// * `path` - the file.
/// * `text` - its text.
///
/// # Returns
///
/// The kind, or `None` for a file the check doesn't read.
pub fn kind(path: &Path, text: &str) -> Option<Kind> {
    let name = path.file_name()?.to_str()?;
    let name = name.strip_suffix(".in").unwrap_or(name);
    match name {
        "CMakeLists.txt" => return Some(Kind::Expectb),
        "Containerfile" | "Dockerfile" => return Some(Kind::Shell),
        "GNUmakefile" | "Makefile" | "makefile" => return Some(Kind::Make),
        _ => {}
    }
    let Some((stem, ext)) = name.rsplit_once('.') else {
        if name.eq_ignore_ascii_case("readme") {
            return Some(Kind::Prose);
        }
        return shebang(text);
    };
    if stem.is_empty() {
        // A dot file, such as .gitignore: not read.
        return None;
    }
    match ext.to_ascii_lowercase().as_str() {
        "c" | "cc" | "cpp" | "cxx" | "h" | "hh" | "hpp" | "java" | "slint" => {
            Some(Kind::CLike)
        }
        "cff" | "yaml" | "yml" | "ytcs" => Some(Kind::Yaml),
        "css" => Some(Kind::Css),
        "expectb" => Some(Kind::Expectb),
        "js" | "mjs" => Some(Kind::JavaScript),
        "md" | "rst" | "txt" => Some(Kind::Prose),
        "mk" => Some(Kind::Make),
        "py" | "pyi" => Some(Kind::Python),
        "rb" => Some(Kind::Ruby),
        "rs" => Some(Kind::Rust),
        "bash" | "sh" | "spec" => Some(Kind::Shell),
        "toml" => Some(Kind::Toml),
        _ => None,
    }
}

/// A file's prose, as [`extract`] finds it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Prose {
    /// The prose, with spaces in place of everything else and every line
    /// break kept, so that line numbers are the original's.
    pub text: String,
    /// The comment blocks of code, as ranges of lines counted from 0,
    /// each a section for citing a quotation in it; empty for a
    /// document, whose sections are its headings'.
    pub blocks: Vec<Range<usize>>,
}

/// A text being read, and which of its characters are prose.
struct Scan {
    /// The text's characters.
    c: Vec<char>,
    /// For each character, whether it is prose.
    prose: Vec<bool>,
    /// For each character, whether it ends a comment's opening marker,
    /// so that a comment line with no words still counts as one.
    marks: Vec<bool>,
}

impl Scan {
    /// Starts reading a text, none of it prose yet.
    ///
    /// # Arguments
    ///
    /// * `text` - the text.
    ///
    /// # Returns
    ///
    /// The scan.
    fn new(text: &str) -> Scan {
        let c: Vec<char> = text.chars().collect();
        let prose = vec![false; c.len()];
        let marks = prose.clone();
        Scan { c, prose, marks }
    }

    /// Tells whether the text at a place starts with a string.
    ///
    /// # Arguments
    ///
    /// * `i` - the place, in characters.
    /// * `s` - the string.
    ///
    /// # Returns
    ///
    /// `true` where it does.
    fn at(&self, i: usize, s: &str) -> bool {
        s.chars()
            .enumerate()
            .all(|(k, ch)| self.c.get(i + k) == Some(&ch))
    }

    /// Marks the rest of a line as prose.
    ///
    /// # Arguments
    ///
    /// * `i` - where the prose starts.
    ///
    /// # Returns
    ///
    /// Where the line ends: its line break, or the text's end.
    fn line_comment(&mut self, mut i: usize) -> usize {
        if i > 0 {
            self.marks[i - 1] = true;
        }
        while i < self.c.len() && self.c[i] != '\n' {
            self.prose[i] = true;
            i += 1;
        }
        i
    }

    /// Skips a string, or marks it as prose.
    ///
    /// # Arguments
    ///
    /// * `i`      - just past the opening delimiter.
    /// * `close`  - the closing delimiter.
    /// * `escape` - whether a backslash escapes the next character.
    /// * `prose`  - whether the string's contents are prose.
    ///
    /// # Returns
    ///
    /// Just past the closing delimiter, or the text's end where it is
    /// never closed.
    fn string(
        &mut self,
        mut i: usize,
        close: &str,
        escape: bool,
        prose: bool,
    ) -> usize {
        while i < self.c.len() {
            if escape && self.c[i] == '\\' {
                i += 2;
                continue;
            }
            if self.at(i, close) {
                return i + close.chars().count();
            }
            self.prose[i] = prose;
            i += 1;
        }
        self.c.len()
    }

    /// Marks a block comment's contents as prose.
    ///
    /// # Arguments
    ///
    /// * `i`      - just past the opening `/*`.
    /// * `nested` - whether comments nest, as in Rust.
    ///
    /// # Returns
    ///
    /// Just past the closing `*/`, or the text's end.
    fn block_comment(&mut self, mut i: usize, nested: bool) -> usize {
        if i > 0 {
            self.marks[i - 1] = true;
        }
        let mut depth = 1;
        while i < self.c.len() {
            if nested && self.at(i, "/*") {
                depth += 1;
                i += 2;
            } else if self.at(i, "*/") {
                depth -= 1;
                i += 2;
                if depth == 0 {
                    return i;
                }
            } else {
                self.prose[i] = true;
                i += 1;
            }
        }
        i
    }

    /// Gives the prose, everything else made a space, line breaks kept,
    /// and the comment blocks: runs of lines each holding a comment.
    ///
    /// # Returns
    ///
    /// The prose and its blocks.
    fn result(&self) -> Prose {
        let text: String = self
            .c
            .iter()
            .zip(&self.prose)
            .map(|(&c, &p)| if p || c == '\n' { c } else { ' ' })
            .collect();
        let mut blocks = Vec::new();
        let mut open: Option<usize> = None;
        let mut line = 0;
        let mut commented = false;
        for k in 0..=self.c.len() {
            let end = k == self.c.len() || self.c[k] == '\n';
            if k < self.c.len() {
                commented |= self.prose[k] || self.marks[k];
            }
            if end {
                match (commented, open) {
                    (true, None) => open = Some(line),
                    (false, Some(a)) => {
                        blocks.push(a..line);
                        open = None;
                    }
                    _ => {}
                }
                line += 1;
                commented = false;
            }
        }
        if let Some(a) = open {
            blocks.push(a..line);
        }
        Prose { text, blocks }
    }

    /// Tells whether the character before a place could end a word of
    /// code: a letter, digit or underscore.
    ///
    /// # Arguments
    ///
    /// * `i` - the place.
    ///
    /// # Returns
    ///
    /// `true` where it could.
    fn after_word(&self, i: usize) -> bool {
        i > 0 && (self.c[i - 1].is_alphanumeric() || self.c[i - 1] == '_')
    }
}

/// Reads Rust, C-like code, JavaScript or CSS.
///
/// # Arguments
///
/// * `s`    - the scan.
/// * `kind` - which of them.
fn c_family(s: &mut Scan, kind: Kind) {
    let mut i = 0;
    while i < s.c.len() {
        let ch = s.c[i];
        if kind != Kind::Css && s.at(i, "//") {
            // A doc comment's third character, / or !, is no prose.
            let doc = matches!(s.c.get(i + 2), Some('/' | '!'));
            i = s.line_comment(i + 2 + usize::from(doc));
        } else if s.at(i, "/*") {
            i = s.block_comment(i + 2, kind == Kind::Rust);
        } else if kind == Kind::Rust
            && (ch == 'r' || ch == 'b' || ch == 'c')
            && !s.after_word(i)
            && raw_rust(s, i).is_some()
        {
            i = raw_rust(s, i).unwrap_or(i + 1);
        } else if kind == Kind::CLike
            && ch == 'R'
            && !s.after_word(i)
            && s.at(i + 1, "\"")
        {
            // C++'s raw string: R"delimiter( ... )delimiter".
            let mut j = i + 2;
            let mut delim = String::new();
            while j < s.c.len() && s.c[j] != '(' && s.c[j] != '\n' {
                delim.push(s.c[j]);
                j += 1;
            }
            i = s.string(j + 1, &format!("){delim}\""), false, false);
        } else if ch == '"' {
            i = s.string(i + 1, "\"", true, false);
        } else if ch == '`' && kind == Kind::JavaScript {
            i = s.string(i + 1, "`", true, false);
        } else if ch == '\'' {
            i = quote_char(s, i, kind);
        } else {
            i += 1;
        }
    }
}

/// Reads a Rust raw string, `r"..."`, `r#"..."#`, `br"..."` or `cr`,
/// where one starts.
///
/// # Arguments
///
/// * `s` - the scan.
/// * `i` - where its prefix starts.
///
/// # Returns
///
/// Just past it, or `None` where no raw string starts there.
fn raw_rust(s: &mut Scan, i: usize) -> Option<usize> {
    let mut j = i;
    if s.c[j] != 'r' {
        j += 1;
    }
    if s.c.get(j) != Some(&'r') {
        return None;
    }
    j += 1;
    let mut hashes = 0;
    while s.c.get(j) == Some(&'#') {
        hashes += 1;
        j += 1;
    }
    if s.c.get(j) != Some(&'"') {
        return None;
    }
    let close = format!("\"{}", "#".repeat(hashes));
    Some(s.string(j + 1, &close, false, false))
}

/// Reads a `'`: a character literal, or in Rust a lifetime.
///
/// # Arguments
///
/// * `s`    - the scan.
/// * `i`    - where the `'` is.
/// * `kind` - the language.
///
/// # Returns
///
/// Just past the literal, or past the `'` alone for a lifetime.
fn quote_char(s: &mut Scan, i: usize, kind: Kind) -> usize {
    if kind == Kind::Rust {
        let escaped = s.c.get(i + 1) == Some(&'\\');
        if !escaped && s.c.get(i + 2) != Some(&'\'') {
            return i + 1;
        }
    }
    let mut j = i + 1;
    while j < s.c.len() && s.c[j] != '\n' {
        if s.c[j] == '\\' {
            j += 2;
            continue;
        }
        if s.c[j] == '\'' {
            return j + 1;
        }
        j += 1;
    }
    i + 1
}

/// Reads one line of shell, from a place to its end: `#` starts a
/// comment where a word starts, outside quotes.
///
/// # Arguments
///
/// * `s` - the scan.
/// * `i` - where to start.
///
/// # Returns
///
/// Where the line ends, and the here-document delimiter it starts, if
/// any, with whether leading tabs are stripped from its lines (`<<-`).
fn shell_line(s: &mut Scan, mut i: usize) -> (usize, Option<(String, bool)>) {
    let mut heredoc = None;
    while i < s.c.len() && s.c[i] != '\n' {
        let ch = s.c[i];
        let word_start = i == 0
            || matches!(s.c[i - 1], ' ' | '\t' | '\n' | ';' | '(' | '&' | '|');
        if ch == '#' && word_start {
            return (s.line_comment(i + 1), heredoc);
        } else if ch == '\'' {
            i = s.string(i + 1, "'", false, false);
        } else if ch == '"' {
            i = s.string(i + 1, "\"", true, false);
        } else if ch == '\\' {
            i += 2;
        } else if s.at(i, "<<") && !s.at(i, "<<<") {
            let mut j = i + 2;
            let strip_tabs = s.c.get(j) == Some(&'-');
            if strip_tabs {
                j += 1;
            }
            while matches!(s.c.get(j), Some(' ' | '\t')) {
                j += 1;
            }
            let mut word = String::new();
            while let Some(&c) = s.c.get(j) {
                if c.is_alphanumeric() || c == '_' {
                    word.push(c);
                } else if !matches!(c, '\'' | '"' | '\\') {
                    break;
                }
                j += 1;
            }
            if word.chars().next().is_some_and(|c| !c.is_ascii_digit()) {
                heredoc = Some((word, strip_tabs));
            }
            i = j;
        } else {
            i += 1;
        }
    }
    (i, heredoc)
}

/// Reads shell: comments, quotes and here-documents.
///
/// # Arguments
///
/// * `s` - the scan.
fn shell(s: &mut Scan) {
    let mut i = 0;
    while i < s.c.len() {
        let (end, heredoc) = shell_line(s, i);
        i = end + 1;
        if let Some((word, strip_tabs)) = heredoc {
            // Skip the here-document's lines, to the one that is its
            // delimiter alone.
            while i < s.c.len() {
                let line_end = s.c[i..]
                    .iter()
                    .position(|&c| c == '\n')
                    .map_or(s.c.len(), |p| i + p);
                let line: String = s.c[i..line_end].iter().collect();
                let line = if strip_tabs {
                    line.trim_start_matches('\t')
                } else {
                    &line
                };
                i = line_end + 1;
                if line == word {
                    break;
                }
            }
        }
    }
}

/// Reads a Makefile: `#` starts a comment outside recipe lines, unless
/// escaped as `\#`; a recipe line, which starts with a tab, is shell.
///
/// # Arguments
///
/// * `s` - the scan.
fn make(s: &mut Scan) {
    let mut i = 0;
    while i < s.c.len() {
        if s.c[i] == '\t' {
            i = shell_line(s, i).0 + 1;
            continue;
        }
        while i < s.c.len() && s.c[i] != '\n' {
            if s.c[i] == '\\' {
                i += 2;
            } else if s.c[i] == '#' {
                i = s.line_comment(i + 1);
            } else {
                i += 1;
            }
        }
        i += 1;
    }
}

/// Reads a language whose comments start with `#` anywhere outside
/// strings: expectb, Ruby and TOML.
///
/// # Arguments
///
/// * `s`    - the scan.
/// * `kind` - which of them.
fn hash(s: &mut Scan, kind: Kind) {
    let mut i = 0;
    let mut line_start = true;
    while i < s.c.len() {
        let ch = s.c[i];
        if kind == Kind::Ruby && line_start && s.at(i, "=begin") {
            // Everything to a line that starts with =end is a comment.
            let mut j = i;
            while j < s.c.len()
                && !(j > i && s.c[j - 1] == '\n' && s.at(j, "=end"))
            {
                s.prose[j] = j >= i + "=begin".len();
                j += 1;
            }
            i = j;
            continue;
        }
        line_start = ch == '\n';
        if ch == '#' {
            i = s.line_comment(i + 1);
        } else if kind == Kind::Toml && s.at(i, "\"\"\"") {
            i = s.string(i + 3, "\"\"\"", true, false);
        } else if kind == Kind::Toml && s.at(i, "'''") {
            i = s.string(i + 3, "'''", false, false);
        } else if ch == '"' {
            i = s.string(i + 1, "\"", true, false);
        } else if ch == '\'' {
            i = s.string(i + 1, "'", kind != Kind::Toml, false);
        } else {
            i += 1;
        }
    }
}

/// Reads Python: `#` comments and docstrings are prose. A docstring is
/// a string that starts its line, where the code before it ends with a
/// `:` (a `def` or `class` header) or there is no code before it (the
/// module's docstring).
///
/// # Arguments
///
/// * `s` - the scan.
fn python(s: &mut Scan) {
    let mut i = 0;
    // Whether the last code seen ends a header, or no code has been
    // seen yet; and whether only white space precedes on this line.
    let mut after_header = true;
    let mut line_start = true;
    while i < s.c.len() {
        let ch = s.c[i];
        if ch == '#' {
            i = s.line_comment(i + 1);
            continue;
        }
        if ch == '\n' {
            line_start = true;
            i += 1;
            continue;
        }
        if ch == ' ' || ch == '\t' {
            i += 1;
            continue;
        }
        // A string, with any prefix of letters such as r, b, f, rb.
        let mut j = i;
        while j < s.c.len() && j - i < 2 && "rRbBuUfF".contains(s.c[j]) {
            j += 1;
        }
        if (j == i || !s.after_word(i))
            && matches!(s.c.get(j), Some('"' | '\''))
        {
            let q = s.c[j];
            let triple: String = [q; 3].iter().collect();
            let doc = line_start && after_header;
            let (open, close) = if s.at(j, &triple) {
                (j + 3, triple)
            } else {
                (j + 1, q.to_string())
            };
            i = s.string(open, &close, true, doc);
            after_header = false;
            line_start = false;
            continue;
        }
        after_header = ch == ':';
        line_start = false;
        i += 1;
    }
}

/// Reads YAML: `#` after white space, or starting a line, is a comment,
/// outside a quoted scalar; a quoted scalar starts with its quote; a
/// block scalar (`|` or `>` ending a line) runs over the lines indented
/// more than the line that starts it.
///
/// # Arguments
///
/// * `s` - the scan.
fn yaml(s: &mut Scan) {
    let lines: Vec<(usize, usize)> = {
        let mut v = Vec::new();
        let mut start = 0;
        for (k, &c) in s.c.iter().enumerate() {
            if c == '\n' {
                v.push((start, k));
                start = k + 1;
            }
        }
        v.push((start, s.c.len()));
        v
    };
    let indent = |s: &Scan, (a, b): (usize, usize)| {
        s.c[a..b].iter().take_while(|&&c| c == ' ').count()
    };
    let mut block: Option<usize> = None;
    for &(a, b) in &lines {
        let blank = s.c[a..b].iter().all(|c| c.is_whitespace());
        if let Some(n) = block {
            if blank || indent(s, (a, b)) > n {
                continue;
            }
            block = None;
        }
        let mut i = a;
        let mut last = ' ';
        while i < b {
            let ch = s.c[i];
            if ch == '#' && (i == a || s.c[i - 1].is_whitespace()) {
                s.line_comment(i + 1);
                break;
            }
            let starts = matches!(last, ' ' | ':' | '-' | '[' | '{' | ',');
            if (ch == '"' || ch == '\'') && starts {
                let end = s.string(i + 1, &ch.to_string(), ch == '"', false);
                i = end.min(b);
                last = ch;
                continue;
            }
            if !ch.is_whitespace() {
                last = ch;
            } else {
                last = ' ';
            }
            i += 1;
        }
        let code: String = s.c[a..b]
            .iter()
            .zip(&s.prose[a..b])
            .filter(|(_, p)| !**p)
            .map(|(c, _)| *c)
            .collect();
        let code = code.trim_end().trim_end_matches('#').trim_end();
        let tail = code.trim_end_matches(['-', '+', '1', '2', '3', '4']);
        if tail.ends_with('|') || tail.ends_with('>') {
            block = Some(indent(s, (a, b)));
        }
    }
}

/// Keeps a text's prose, as its kind finds it.
///
/// # Arguments
///
/// * `kind` - the file's kind.
/// * `text` - its text.
///
/// # Returns
///
/// The prose and, for code, its comment blocks.
pub fn extract(kind: Kind, text: &str) -> Prose {
    if kind == Kind::Prose {
        return Prose {
            text: text.to_string(),
            blocks: Vec::new(),
        };
    }
    let mut s = Scan::new(text);
    match kind {
        Kind::CLike | Kind::Css | Kind::JavaScript | Kind::Rust => {
            c_family(&mut s, kind);
        }
        Kind::Expectb | Kind::Ruby | Kind::Toml => hash(&mut s, kind),
        Kind::Make => make(&mut s),
        Kind::Python => python(&mut s),
        Kind::Shell => shell(&mut s),
        Kind::Yaml => yaml(&mut s),
        Kind::Prose => {}
    }
    s.result()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The prose of a text as words, for comparing.
    ///
    /// # Arguments
    ///
    /// * `kind` - the kind.
    /// * `text` - the text.
    ///
    /// # Returns
    ///
    /// The prose's words, joined by single spaces.
    fn prose(kind: Kind, text: &str) -> String {
        let p = extract(kind, text).text;
        assert_eq!(p.lines().count(), text.lines().count(), "{text}");
        p.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// Each kind is known by its name, a template by its name without
    /// `.in`, and a file with no extension by its `#!` line.
    #[test]
    fn knows_kinds_by_name_and_interpreter() {
        let k = |name: &str, text: &str| kind(Path::new(name), text);
        assert_eq!(k("a/b.rs", ""), Some(Kind::Rust));
        assert_eq!(k("x.rst", ""), Some(Kind::Prose));
        assert_eq!(k("README", ""), Some(Kind::Prose));
        assert_eq!(k("Makefile", ""), Some(Kind::Make));
        assert_eq!(k("links.sh.in", ""), Some(Kind::Shell));
        assert_eq!(k("tool", "#!/bin/sh\n"), Some(Kind::Shell));
        assert_eq!(k("tool", "#!/usr/bin/env python3\n"), Some(Kind::Python));
        assert_eq!(k("c.ytcs", ""), Some(Kind::Yaml));
        assert_eq!(k("lib", "# shellcheck shell=bash\n"), Some(Kind::Shell));
        assert_eq!(k("Containerfile", ""), Some(Kind::Shell));
        for n in [
            "a.xtce",
            "a.xml",
            "a.xtcs",
            "a.html",
            "a.json",
            ".gitignore",
        ] {
            assert_eq!(k(n, ""), None, "{n}");
        }
        assert_eq!(k("tool", "binary"), None);
    }

    /// Rust: comments of every form are prose; strings, raw strings,
    /// characters and a `"` in a character literal are not, and a
    /// lifetime doesn't open one.
    #[test]
    fn reads_rust_comments_only() {
        let t = "/// doc one\nfn f<'a>(x: &'a str) {\n\
                 let s = \"no // not\"; let c = '\"'; // two\n\
                 let r = r##\"raw \"# here\"##; /* three /* four */ five */\n\
                 }";
        assert_eq!(prose(Kind::Rust, t), "doc one two three four five");
    }

    /// C-like code: line and block comments; strings, characters and
    /// C++ raw strings are not prose.
    #[test]
    fn reads_c_comments_only() {
        let t = "int a = '\"'; /* one\n * two */ char *s = \"// no\";\n\
                 auto r = R\"x(/* no */)x\"; // three";
        assert_eq!(prose(Kind::CLike, t), "one * two three");
    }

    /// Python: comments and docstrings are prose, other strings not.
    #[test]
    fn reads_python_comments_and_docstrings() {
        let t = "\"\"\"Module doc.\"\"\"\nimport x  # one\n\
                 def f(a):\n    \"\"\"Doc\n    more.\"\"\"\n\
                 b = \"# no\"\n    c = '''data'''\n";
        assert_eq!(prose(Kind::Python, t), "Module doc. one Doc more.");
    }

    /// Shell: `#` where a word starts; not in quotes, `$#`, or a
    /// here-document.
    #[test]
    fn reads_shell_comments_only() {
        let t = "# one\necho \"# no\" '# no' $# a#b # two\n\
                 cat <<EOF\n# no\nEOF\necho x # three";
        assert_eq!(prose(Kind::Shell, t), "one two three");
    }

    /// Makefiles: `#` outside recipes and not escaped; a recipe line is
    /// shell.
    #[test]
    fn reads_make_comments_only() {
        let t = "# one\nA = x \\# no # two\nt:\n\techo '# no' # three\n";
        assert_eq!(prose(Kind::Make, t), "one two three");
    }

    /// TOML: `#` outside its four kinds of string.
    #[test]
    fn reads_toml_comments_only() {
        let t =
            "# one\na = \"# no\" # two\nb = '# no'\nc = \"\"\"\n# no\n\"\"\"";
        assert_eq!(prose(Kind::Toml, t), "one two");
    }

    /// YAML: `#` after white space, outside quoted and block scalars.
    #[test]
    fn reads_yaml_comments_only() {
        let t = "# one\na: \"# no\" # two\nb: it's#not\nc: |\n  # no\n\
                 d: 1 # three";
        assert_eq!(prose(Kind::Yaml, t), "one two three");
    }

    /// Ruby: `#` comments and `=begin` blocks.
    #[test]
    fn reads_ruby_comments() {
        let t = "x = \"# no\" # one\n=begin\ntwo\n=end\ny = 1";
        assert_eq!(prose(Kind::Ruby, t), "one two");
    }

    /// Documents are all prose.
    #[test]
    fn documents_are_all_prose() {
        assert_eq!(prose(Kind::Prose, "a \"b\" // c"), "a \"b\" // c");
    }

    /// A run of comment lines is one block, a blank comment line
    /// included; code between comments ends one.
    #[test]
    fn finds_comment_blocks() {
        let t = "// a\n//\n// b\nlet x = 1;\n/* c\n\n d */\nfn f() {}";
        assert_eq!(extract(Kind::Rust, t).blocks, vec![0..3, 4..7]);
    }
}
