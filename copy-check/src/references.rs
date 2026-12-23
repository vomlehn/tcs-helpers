//! The sources the TCS projects are checked against: every third-party
//! text in tcs-xtce's `references` directory, which its Makefile fetches.
//!
//! All are third-party works: the XTCE schemas and specifications are
//! the Object Management Group's, the books are CCSDS's, and `xml.xsd`,
//! the schema of the `xml:` attributes, is W3C's. Two files there are
//! left out as copies of others: `SpaceSystem.xsd` is the newest schema,
//! `xtce-1.3.xsd`, and `XTCE.pdf` the newest specification,
//! `XTCE-1.3.pdf`.

use std::fs;
use std::path::Path;

use crate::{Error, Guard, pdf};

/// One source in the references directory.
struct Source {
    /// Its file name in the directory.
    file: &'static str,
    /// What it is, for messages.
    title: &'static str,
}

/// The schemas whose annotations are sources: the XTCE schemas, oldest
/// first, then W3C's schema of the `xml:` attributes, which the XTCE
/// schemas import.
const SCHEMAS: &[Source] = &[
    Source {
        file: "xtce-1.1.xsd",
        title: "the XTCE 1.1 schema's annotations",
    },
    Source {
        file: "xtce-1.2.xsd",
        title: "the XTCE 1.2 schema's annotations",
    },
    Source {
        file: "xtce-1.3.xsd",
        title: "the XTCE 1.3 schema's annotations",
    },
    Source {
        file: "xml.xsd",
        title: "W3C's schema of the xml: attributes, its annotations",
    },
];

/// The PDFs whose texts are sources: the XTCE specifications, oldest
/// first, then the CCSDS books by number.
const PDFS: &[Source] = &[
    Source {
        file: "XTCE-1.1.pdf",
        title: "the XTCE 1.1 specification",
    },
    Source {
        file: "XTCE-1.2.pdf",
        title: "the XTCE 1.2 specification",
    },
    Source {
        file: "XTCE-1.3.pdf",
        title: "the XTCE 1.3 specification",
    },
    Source {
        file: "CCSDS-133x0b2e2.pdf",
        title: "CCSDS 133.0-B-2, the Space Packet Protocol",
    },
    Source {
        file: "CCSDS-660x0b2.pdf",
        title: "CCSDS 660.0-B-2, CCSDS's adoption of XTCE 1.2",
    },
    Source {
        file: "CCSDS-660x1g2.pdf",
        title: "CCSDS 660.1-G-2, the XTCE Green Book",
    },
];

/// What to do about a source missing from the references directory.
const FETCH: &str = "fetch the sources with `make -C references all \
                     editor` in a tcs-xtce checkout, and give the check its \
                     references directory with --references DIR";

/// Reads every source in a references directory.
///
/// # Arguments
///
/// * `dir`   - the references directory: tcs-xtce's `references`.
/// * `cache` - the directory that caches the PDFs' texts.
///
/// # Returns
///
/// The guard, holding them all.
///
/// # Errors
///
/// [`Error::MissingSource`] where any source is missing, since a check
/// against fewer than all of them could pass a copy; otherwise as
/// [`pdf::text`] and [`Guard::add_schema`] fail.
pub fn load(dir: &Path, cache: &Path) -> Result<Guard, Error> {
    for s in SCHEMAS.iter().chain(PDFS) {
        let p = dir.join(s.file);
        if !p.is_file() {
            return Err(Error::MissingSource {
                path: p.display().to_string(),
                hint: FETCH.to_string(),
            });
        }
    }
    let mut g = Guard::default();
    for s in SCHEMAS {
        let p = dir.join(s.file);
        let t = fs::read_to_string(&p).map_err(|e| Error::Io {
            path: p.display().to_string(),
            message: e.to_string(),
        })?;
        let name = format!("{} ({})", s.title, s.file);
        g.add_schema(&name, &t)?;
        // W3C's schema defines no XTCE names.
        if s.file != "xml.xsd" {
            g.add_names(&name, &t)?;
        }
    }
    for s in PDFS {
        let t = pdf::text(&dir.join(s.file), cache)?;
        g.add(&format!("{} ({})", s.title, s.file), &t);
    }
    Ok(g)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A references directory missing a source is refused, naming the
    /// file and the option that gives the directory.
    #[test]
    fn refuses_a_missing_source() {
        let dir = std::env::temp_dir()
            .join(format!("tcs-copy-check-refs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let e = load(&dir, &dir.join("cache")).unwrap_err();
        let m = e.to_string();
        assert!(m.contains("xtce-1.1.xsd"), "{m}");
        assert!(m.contains("--references"), "{m}");
        fs::remove_dir_all(&dir).unwrap();
    }
}
