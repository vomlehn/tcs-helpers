//! The texts of the source PDFs, made by pdftotext and cached.
//!
//! pdftotext, from poppler-utils, is run as a separate program, never
//! linked or shipped. Each text is cached in a directory of the caller's
//! choosing as `<PDF's file name>.<SHA-256 of the PDF>.txt`, so a PDF
//! that changes is turned into text again, and the older text of it is
//! removed.

use std::fs;
use std::path::Path;
use std::process::Command;

use sha2::{Digest, Sha256};

use crate::Error;

/// Writes bytes as lower-case hexadecimal.
///
/// # Arguments
///
/// * `bytes` - the bytes.
///
/// # Returns
///
/// Two digits a byte.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Makes an [`Error::Io`] for a path.
///
/// # Arguments
///
/// * `path` - the file or directory.
/// * `e`    - what the system said.
///
/// # Returns
///
/// The error.
fn io(path: &Path, e: &std::io::Error) -> Error {
    Error::Io {
        path: path.display().to_string(),
        message: e.to_string(),
    }
}

/// Gives a PDF's text, from the cache where it holds the text of the
/// PDF as it is now, and otherwise from pdftotext, caching it.
///
/// # Arguments
///
/// * `pdf`   - the PDF.
/// * `cache` - the cache directory, made where missing.
///
/// # Returns
///
/// The text.
///
/// # Errors
///
/// [`Error::Io`] where the PDF, the cache or a cached text can't be
/// read or written; [`Error::Pdf`] where pdftotext can't be run or
/// fails.
pub fn text(pdf: &Path, cache: &Path) -> Result<String, Error> {
    let bytes = fs::read(pdf).map_err(|e| io(pdf, &e))?;
    let name = pdf
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let cached =
        cache.join(format!("{name}.{}.txt", hex(&Sha256::digest(&bytes))));
    if cached.is_file() {
        return fs::read_to_string(&cached).map_err(|e| io(&cached, &e));
    }
    fs::create_dir_all(cache).map_err(|e| io(cache, &e))?;
    // Written under a name of its own, then renamed, so that a check
    // stopped part way never leaves half a text that looks whole.
    let part = cache.join(format!("{name}.{}.part", std::process::id()));
    let out = Command::new("pdftotext")
        .args(["-q", "-enc", "UTF-8"])
        .arg(pdf)
        .arg(&part)
        .output()
        .map_err(|e| Error::Pdf {
            path: pdf.display().to_string(),
            message: if e.kind() == std::io::ErrorKind::NotFound {
                "pdftotext isn't installed; install poppler-utils (apt \
                 install poppler-utils, or dnf install poppler-utils)"
                    .to_string()
            } else {
                e.to_string()
            },
        })?;
    if !out.status.success() {
        let _ = fs::remove_file(&part);
        return Err(Error::Pdf {
            path: pdf.display().to_string(),
            message: format!(
                "it ended with {}: {}; check that the file is a whole PDF, \
                 and fetch it again if not",
                out.status,
                String::from_utf8_lossy(&out.stderr).trim()
            ),
        });
    }
    let t = fs::read_to_string(&part).map_err(|e| io(&part, &e))?;
    // The texts of this PDF's earlier contents are of no more use.
    let prefix = format!("{name}.");
    for e in fs::read_dir(cache).map_err(|e| io(cache, &e))? {
        let p = e.map_err(|e| io(cache, &e))?.path();
        let f = p.file_name().map(|n| n.to_string_lossy().into_owned());
        if f.is_some_and(|f| f.starts_with(&prefix) && f.ends_with(".txt")) {
            fs::remove_file(&p).map_err(|e| io(&p, &e))?;
        }
    }
    fs::rename(&part, &cached).map_err(|e| io(&cached, &e))?;
    Ok(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bytes are written two lower-case digits each.
    #[test]
    fn hex_is_two_lower_case_digits_a_byte() {
        assert_eq!(hex(&[0x00, 0x0a, 0xff]), "000aff");
    }

    /// A PDF that isn't one is refused with pdftotext's complaint, and
    /// nothing is left in the cache.
    #[test]
    fn refuses_a_file_that_isnt_a_pdf() {
        let dir = std::env::temp_dir()
            .join(format!("tcs-copy-check-pdf-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let pdf = dir.join("bad.pdf");
        fs::write(&pdf, "not a PDF").unwrap();
        let cache = dir.join("cache");
        assert!(matches!(text(&pdf, &cache), Err(Error::Pdf { .. })));
        assert_eq!(fs::read_dir(&cache).unwrap().count(), 0);
        fs::remove_dir_all(&dir).unwrap();
    }

    /// A PDF of one page that reads "WORDS".
    ///
    /// # Arguments
    ///
    /// * `words` - the page's text, letters and spaces only.
    ///
    /// # Returns
    ///
    /// The PDF. Its cross-reference table is left out, which pdftotext
    /// makes up for by reading the objects in order.
    fn one_page(words: &str) -> String {
        let stream = format!("BT /F1 12 Tf 10 50 Td ({words}) Tj ET");
        format!(
            "%PDF-1.4\n\
             1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n\
             2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n\
             3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 300 100]\
             /Contents 4 0 R/Resources<</Font<</F1 5 0 R>>>>>>endobj\n\
             4 0 obj<</Length {}>>stream\n{stream}\nendstream endobj\n\
             5 0 obj<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>\
             endobj\ntrailer<</Root 1 0 R>>\n%%EOF\n",
            stream.len()
        )
    }

    /// A PDF's text is cached, read from the cache while the PDF is
    /// unchanged, and made again when it changes, the older text then
    /// removed.
    #[test]
    fn caches_and_remakes_the_text() {
        let dir = std::env::temp_dir()
            .join(format!("tcs-copy-check-cache-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let pdf = dir.join("t.pdf");
        let cache = dir.join("cache");
        fs::write(&pdf, one_page("first words")).unwrap();
        assert!(text(&pdf, &cache).unwrap().contains("first words"));
        let cached: Vec<_> = fs::read_dir(&cache).unwrap().collect();
        assert_eq!(cached.len(), 1);
        let path = cached.into_iter().next().unwrap().unwrap().path();
        // The cache is what is read while the PDF is unchanged.
        fs::write(&path, "from the cache").unwrap();
        assert_eq!(text(&pdf, &cache).unwrap(), "from the cache");
        fs::write(&pdf, one_page("second words")).unwrap();
        assert!(text(&pdf, &cache).unwrap().contains("second words"));
        let left: Vec<_> = fs::read_dir(&cache)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        assert_eq!(left.len(), 1);
        assert_ne!(left[0], path);
        fs::remove_dir_all(&dir).unwrap();
    }
}
