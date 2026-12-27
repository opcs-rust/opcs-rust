//! An OPCS-4 Tabular List loaded from a release file, per
//! spec/05-release-file.md.
//!
//! This crate ships no classification content. Load the codes-and-titles
//! file from your own OPCS-4 release (NHS England TRUD) with
//! [`Classification::from_reader`].

use std::collections::BTreeMap;
use std::fmt;
use std::io::{BufRead, Read};

use crate::code::{Category, Code, ParseError};

/// Why a release file could not be loaded.
#[derive(Debug)]
#[non_exhaustive]
pub enum LoadError {
    /// Reading the input failed.
    Io(std::io::Error),
    /// Input exceeds the file or physical line limit (spec/05 rule 1).
    TooLarge {
        /// First line exceeding a limit.
        line: usize,
    },
    /// A line is not UTF-8 text (spec/05 rule 1).
    NotUtf8 {
        /// One-based line number.
        line: usize,
    },
    /// A line has no tab between the code and the title (spec/05 rule 1).
    MissingTab {
        /// One-based line number.
        line: usize,
    },
    /// A line's code column is neither a category nor a code (spec/05 rule 2).
    BadCode {
        /// One-based line number.
        line: usize,
        /// Why the code column did not parse.
        error: ParseError,
    },
    /// A line's title column is empty (spec/05 rule 1).
    EmptyTitle {
        /// One-based line number.
        line: usize,
    },
    /// The same category or code appears on two lines (spec/05 rule 3).
    Duplicate {
        /// One-based line number of the second occurrence.
        line: usize,
        /// The repeated code or category, canonical form.
        code: String,
    },
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "read failed: {e}"),
            Self::TooLarge { line } => write!(
                f,
                "line {line}: release exceeds 1 MiB per line or 16 MiB total"
            ),
            Self::NotUtf8 { line } => write!(f, "line {line}: not UTF-8 text"),
            Self::MissingTab { line } => write!(f, "line {line}: no tab between code and title"),
            Self::BadCode { line, error } => write!(f, "line {line}: {error}"),
            Self::EmptyTitle { line } => write!(f, "line {line}: empty title"),
            Self::Duplicate { line, code } => write!(f, "line {line}: duplicate {code}"),
        }
    }
}

impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            Self::BadCode { error, .. } => Some(error),
            _ => None,
        }
    }
}

impl From<std::io::Error> for LoadError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

// Field order implements spec/01 rule 6 without changing public Ord.
// Compute the chapter once per lookup, outside the tree comparisons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct CategoryKey {
    chapter: char,
    section: Section,
    category: Category,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Section {
    Regular,
    Overflow,
    Y90,
}

impl From<Category> for CategoryKey {
    fn from(category: Category) -> Self {
        let (chapter, section) = match category.as_str() {
            "Y90" => ('Y', Section::Y90),
            _ if category.is_overflow() => (
                category.chapter().map_or(char::MAX, crate::Chapter::letter),
                Section::Overflow,
            ),
            _ => (category.letter(), Section::Regular),
        };
        Self {
            chapter,
            section,
            category,
        }
    }
}

type CodeKey = (CategoryKey, u8);

fn code_key(code: Code) -> CodeKey {
    let rank = match code.subdivision() {
        0 => 10,
        digit => digit,
    };
    (code.category().into(), rank)
}

/// The categories and codes of one OPCS-4 release, with their titles.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Classification {
    categories: BTreeMap<CategoryKey, String>,
    codes: BTreeMap<CodeKey, (Code, String)>,
}

impl Classification {
    /// Load tab-separated `CODE<TAB>TITLE` lines (spec/05). A code column of
    /// three characters is a category heading; four (`A011`) or five
    /// (`A01.1`) is a code. Blank lines and a UTF-8 byte order mark at the
    /// start of the file are skipped; trailing `\r` is removed. Columns after
    /// the title are ignored. The code column must be unpadded.
    ///
    /// # Errors
    ///
    /// Returns [`LoadError`] for the first bad line, with its line number, or
    /// for a failed read. Input is limited to 16 MiB and 1 MiB per line (excluding LF).
    pub fn from_reader<R: BufRead>(reader: R) -> Result<Self, LoadError> {
        let mut out = Self::default();
        // Read at most one byte past either limit, even without a delimiter.
        const LINE: usize = 1_048_576;
        let mut input = reader.take(16_777_217);
        let mut bytes = Vec::new();
        for line_no in 1_usize.. {
            bytes.clear();
            if input
                .by_ref()
                .take(1_048_577)
                .read_until(b'\n', &mut bytes)?
                == 0
            {
                break;
            }
            if bytes.last() == Some(&b'\n') {
                bytes.pop();
            }
            if bytes.len() > LINE || input.limit() == 0 {
                return Err(LoadError::TooLarge { line: line_no });
            }
            let raw =
                std::str::from_utf8(&bytes).map_err(|_| LoadError::NotUtf8 { line: line_no })?;
            let text = match raw.strip_prefix('\u{feff}') {
                Some(rest) if line_no == 1 => rest,
                _ => raw,
            }
            .trim_end_matches('\r');
            if text.trim().is_empty() {
                continue;
            }
            let mut cols = text.split('\t');
            let key = cols.next().unwrap_or("");
            let title = cols
                .next()
                .ok_or(LoadError::MissingTab { line: line_no })?
                .trim();
            if title.is_empty() {
                return Err(LoadError::EmptyTitle { line: line_no });
            }
            out.insert(key, title, line_no)?;
        }
        Ok(out)
    }

    fn insert(&mut self, key: &str, title: &str, line: usize) -> Result<(), LoadError> {
        let dup = |code: String| LoadError::Duplicate { line, code };
        if key.chars().count() == 3 {
            let c = Category::parse(key).map_err(|error| LoadError::BadCode { line, error })?;
            if self.categories.insert(c.into(), title.to_owned()).is_some() {
                return Err(dup(c.to_string()));
            }
        } else {
            let c = Code::parse(key).map_err(|error| LoadError::BadCode { line, error })?;
            if self
                .codes
                .insert(code_key(c), (c, title.to_owned()))
                .is_some()
            {
                return Err(dup(c.to_string()));
            }
        }
        Ok(())
    }

    /// Number of four-character codes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.codes.len()
    }

    /// True when no codes were loaded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.codes.is_empty()
    }

    /// True when the release contains this code.
    #[must_use]
    pub fn contains(&self, code: Code) -> bool {
        self.codes.contains_key(&code_key(code))
    }

    /// The title of a code.
    #[must_use]
    pub fn title(&self, code: Code) -> Option<&str> {
        self.codes.get(&code_key(code)).map(|(_, t)| t.as_str())
    }

    /// The title of a category heading.
    #[must_use]
    pub fn category_title(&self, category: Category) -> Option<&str> {
        self.categories.get(&category.into()).map(String::as_str)
    }

    /// Every code with its title, in Tabular List order.
    pub fn codes(&self) -> impl Iterator<Item = (Code, &str)> {
        self.codes.values().map(|(c, t)| (*c, t.as_str()))
    }

    /// Every category heading with its title, in Tabular List order.
    pub fn categories(&self) -> impl Iterator<Item = (Category, &str)> {
        self.categories
            .iter()
            .map(|(key, t)| (key.category, t.as_str()))
    }

    /// The codes in one category, in Tabular List order (spec/05 rule 5).
    pub fn codes_in(&self, category: Category) -> impl Iterator<Item = (Code, &str)> {
        let key = CategoryKey::from(category);
        self.codes
            .range((key, u8::MIN)..=(key, u8::MAX))
            .map(|(_, (code, title))| (*code, title.as_str()))
    }

    /// Codes whose title contains every whitespace-separated word of `query`,
    /// ignoring case, in Tabular List order. An empty query matches nothing.
    #[must_use]
    pub fn search(&self, query: &str) -> Vec<(Code, &str)> {
        let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
        if words.is_empty() {
            return Vec::new();
        }
        self.codes()
            .filter(|(_, t)| {
                let t = t.to_lowercase();
                words.iter().all(|w| t.contains(w.as_str()))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Hand-written rows (spec/05 rule 4): not a release extract.
    const SAMPLE: &str = "\u{feff}C47\tClosure of cornea\r\nC47.8\tOther specified closure of cornea\r\nC479\tUnspecified closure of cornea\r\n\nZ94.2\tRight sided operation\textra\n";

    #[test]
    fn input_limits_rule_1() {
        let row = " ".repeat(1_048_576);
        assert!(Classification::from_reader(format!("{row}\n").as_bytes()).is_ok());
        let err = Classification::from_reader(format!("{row}x").as_bytes()).unwrap_err();
        assert!(err.to_string().starts_with("line 1: release exceeds"));
        let mut file = format!("{}\n", " ".repeat(1_048_575)).repeat(16);
        assert!(Classification::from_reader(file.as_bytes()).is_ok());
        file.push(' ');
        assert!(matches!(
            Classification::from_reader(file.as_bytes()),
            Err(LoadError::TooLarge { line: 17 })
        ));
    }

    #[test]
    fn loads_and_queries() {
        let c = Classification::from_reader(SAMPLE.as_bytes()).unwrap();
        assert_eq!(c.len(), 3);
        assert!(!c.is_empty());
        let cat = Category::parse("C47").unwrap();
        assert_eq!(c.category_title(cat), Some("Closure of cornea"));
        assert_eq!(
            c.title(Code::parse("C47.9").unwrap()),
            Some("Unspecified closure of cornea")
        );
        assert_eq!(c.codes_in(cat).count(), 2);
        assert_eq!(c.categories().count(), 1);
        assert!(c.contains(Code::parse("Z94.2").unwrap()));
        assert!(!c.contains(Code::parse("Z94.3").unwrap()));
        assert!(!c.contains(Code::parse("C47.1").unwrap()));
        let hits = c.search("CLOSURE unspecified");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].0.as_str(), "C47.9");
        assert!(c.search("   ").is_empty());
    }

    #[test]
    fn publication_order_and_category_bounds() {
        let categories = [
            "L99", "O01", "O56", "M01", "W37", "W38", "W39", "O06", "X01", "Y99", "O44", "O48",
            "Y90", "Z01", "Z99", "O11", "O57", "O99",
        ];
        let mut rows = String::from("W38.0\tsample zero\nW38.9\tsample nine\n");
        for cat in categories.iter().rev() {
            rows.push_str(&format!("{cat}\tgroup\n{cat}1\tsample\n"));
        }
        let release = Classification::from_reader(rows.as_bytes()).unwrap();
        assert_eq!(
            release
                .categories()
                .map(|(c, _)| c.to_string())
                .collect::<Vec<_>>(),
            categories
        );
        let expected = [
            "L99.1", "O01.1", "O56.1", "M01.1", "W37.1", "W38.1", "W38.9", "W38.0", "W39.1",
            "O06.1", "X01.1", "Y99.1", "O44.1", "O48.1", "Y90.1", "Z01.1", "Z99.1", "O11.1",
            "O57.1", "O99.1",
        ];
        let codes: Vec<_> = release.codes().collect();
        assert_eq!(
            codes.iter().map(|(c, _)| c.to_string()).collect::<Vec<_>>(),
            expected
        );
        assert_eq!(release.search("sample"), codes);
        for (cat, title) in release.categories() {
            assert_eq!(release.category_title(cat), Some(title));
            assert!(
                release
                    .codes_in(cat)
                    .eq(codes.iter().copied().filter(|(c, _)| c.category() == cat))
            );
        }
        assert_eq!(release.codes_in("W40".parse().unwrap()).count(), 0);
        for (code, title) in codes {
            assert!(release.contains(code));
            assert_eq!(release.title(code), Some(title));
        }
    }

    #[test]
    fn rejects_padded_keys_rule_2() {
        for key in [" A01", "A01 ", " A011 ", "A01.1 ", "\u{a0}A011"] {
            let rows = format!("A02\tsample\n{key}\ttitle\n");
            assert!(
                matches!(
                    Classification::from_reader(rows.as_bytes()),
                    Err(LoadError::BadCode { line: 2, .. })
                ),
                "{key:?}"
            );
        }
    }

    #[test]
    fn empty_means_no_codes() {
        for text in ["", "\n\r\n", "C47\tClosure of cornea\n"] {
            let c = Classification::from_reader(text.as_bytes()).unwrap();
            assert!(c.is_empty(), "{text:?}");
            assert_eq!(c.len(), 0, "{text:?}");
        }
    }

    #[test]
    fn error_sources_preserve_io_and_parse_failures() {
        use std::error::Error;
        struct Broken;
        impl std::io::Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                Err(std::io::ErrorKind::InvalidData.into())
            }
        }
        let io = Classification::from_reader(std::io::BufReader::new(Broken)).unwrap_err();
        assert!(io.to_string().starts_with("read failed: "));
        assert_eq!(
            io.source()
                .unwrap()
                .downcast_ref::<std::io::Error>()
                .unwrap()
                .kind(),
            std::io::ErrorKind::InvalidData
        );
        let bad = Classification::from_reader(&b"I01\tx"[..]).unwrap_err();
        assert_eq!(
            bad.source().unwrap().downcast_ref::<ParseError>(),
            Some(&ParseError::Letter { found: 'I' })
        );
        let missing = Classification::from_reader(&b"A01"[..]).unwrap_err();
        assert!(missing.source().is_none());
    }

    #[test]
    fn errors_name_the_line() {
        let e = |s: &str| {
            Classification::from_reader(s.as_bytes())
                .unwrap_err()
                .to_string()
        };
        assert_eq!(e("A01.1 no tab"), "line 1: no tab between code and title");
        assert_eq!(e("\nA01.1\t "), "line 2: empty title");
        assert!(e("I01.1\tx").starts_with("line 1: "));
        assert!(e("A01\tx\nA01\ty").contains("duplicate A01"));
        assert!(e("A011\tx\nA01.1\ty").contains("duplicate A01.1"));
        assert!(e("A1\tx").contains("wrong length"));
        // Only a byte order mark at the start of the file is skipped.
        assert!(e("A01\tx\n\u{feff}A02\ty").starts_with("line 2: "));
        let not_utf8 = Classification::from_reader(&b"A01\tx\nA011\t\xff"[..]).unwrap_err();
        assert_eq!(not_utf8.to_string(), "line 2: not UTF-8 text");
    }
}
