//! OPCS-4 category and code identifiers, per spec/01-code-structure.md.

use core::fmt;
use core::str::FromStr;

use crate::chapter::Chapter;

/// Why a string is not a syntactically valid OPCS-4 category or code
/// (spec/01 rules 1-4).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseError {
    /// The input has the wrong number of characters for the expected form.
    Length {
        /// Number of characters found.
        found: usize,
    },
    /// The first character is not an OPCS-4 chapter letter or the overflow
    /// letter `O` (spec/01 rule 2: `I` is never used).
    Letter {
        /// The character found in the first position.
        found: char,
    },
    /// A character after the first is not an ASCII digit where one is required.
    Digit {
        /// Zero-based character position.
        position: usize,
        /// The character found.
        found: char,
    },
    /// A four-character code has a separator other than `.` before its last
    /// digit.
    Separator {
        /// The character found where `.` belongs.
        found: char,
    },
}

/// A zero-based index as people count, from 1 (spec/01 rule 4, spec/03).
pub(crate) fn ordinal(index: usize) -> String {
    index
        .checked_add(1)
        .map_or_else(|| format!("{index}+1"), |n| n.to_string())
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length { found } => write!(f, "wrong length: {found} characters"),
            Self::Letter { found } => {
                write!(
                    f,
                    "{found:?} is not an OPCS-4 chapter letter or the overflow letter O"
                )
            }
            Self::Digit { position, found } => {
                write!(
                    f,
                    "expected a digit at position {}, found {found:?}",
                    ordinal(*position)
                )
            }
            Self::Separator { found } => {
                write!(f, "expected '.' before the last digit, found {found:?}")
            }
        }
    }
}

impl std::error::Error for ParseError {}

/// True for the letters that begin an OPCS-4 category: the 24 chapter letters
/// plus the overflow letter `O` (spec/01 rule 2).
const fn is_category_letter(c: u8) -> bool {
    matches!(c, b'A'..=b'H' | b'J'..=b'Z')
}

fn check_letter(c: char) -> Result<u8, ParseError> {
    u8::try_from(c)
        .ok()
        .filter(|b| is_category_letter(*b))
        .ok_or(ParseError::Letter { found: c })
}

fn check_digit(c: char, position: usize) -> Result<u8, ParseError> {
    u8::try_from(c)
        .ok()
        .filter(u8::is_ascii_digit)
        .ok_or(ParseError::Digit { position, found: c })
}

/// A three-character OPCS-4 category such as `H22` (spec/01 rule 1).
///
/// A category is a heading, not a codable value: PRule 4 requires coding at
/// four-character level, so sequences hold [`Code`]s, never categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Category {
    bytes: [u8; 3],
}

impl Category {
    /// Parse exactly three characters: a category letter and two digits.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError`] for length first, then the first invalid character.
    pub fn parse(s: &str) -> Result<Self, ParseError> {
        let chars: Vec<char> = s.chars().take(4).collect();
        let [l, d1, d2] = chars.as_slice() else {
            return Err(ParseError::Length {
                found: s.chars().count(),
            });
        };
        Ok(Self {
            bytes: [
                check_letter(*l)?,
                check_digit(*d1, 1)?,
                check_digit(*d2, 2)?,
            ],
        })
    }

    /// The canonical text, e.g. `"H22"`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.bytes).unwrap_or("")
    }

    /// The first character, e.g. `'H'` (or `'O'` for an overflow category).
    #[must_use]
    pub fn letter(&self) -> char {
        char::from(self.bytes[0])
    }

    /// The two-digit number, 0-99.
    #[must_use]
    pub fn number(&self) -> u8 {
        self.as_str()
            .get(1..)
            .and_then(|n| n.parse().ok())
            .unwrap_or(0)
    }

    /// True for an overflow category, whose letter is `O` whatever chapter it
    /// belongs to (spec/02 rule 3, PRule 5).
    #[must_use]
    pub fn is_overflow(&self) -> bool {
        self.bytes[0] == b'O'
    }

    /// The chapter this category belongs to; see [`Chapter::of_category`].
    #[must_use]
    pub fn chapter(&self) -> Option<Chapter> {
        Chapter::of_category(*self)
    }
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Category {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

/// A four-character OPCS-4 code such as `H22.9` (spec/01 rules 1-5).
///
/// Ordering compares canonical text. [`crate::Classification`] iterates
/// in publication order instead (spec/01 rule 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Code {
    /// Canonical form with the dot, e.g. `b"H22.9"`.
    bytes: [u8; 5],
}

impl Code {
    /// Parse a four-character code, written with the dot (`H22.9`) or
    /// without it (`H229`, the form some release files use).
    ///
    /// Input is not trimmed or case-folded: `" h22.9"` is an error.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError`] for length first, then the first invalid character.
    pub fn parse(s: &str) -> Result<Self, ParseError> {
        let chars: Vec<char> = s.chars().take(6).collect();
        let (l, d1, d2, separator, d3, position) = match chars.as_slice() {
            [l, d1, d2, sep, d3] => (*l, *d1, *d2, Some(*sep), *d3, 4),
            [l, d1, d2, d3] => (*l, *d1, *d2, None, *d3, 3),
            _ => {
                return Err(ParseError::Length {
                    found: s.chars().count(),
                });
            }
        };
        let letter = check_letter(l)?;
        let first = check_digit(d1, 1)?;
        let second = check_digit(d2, 2)?;
        if let Some(found) = separator.filter(|&c| c != '.') {
            return Err(ParseError::Separator { found });
        }
        Ok(Self {
            bytes: [letter, first, second, b'.', check_digit(d3, position)?],
        })
    }

    /// Build from canonical bytes known at compile time to be valid, e.g.
    /// `*b"Z94.2"`. Crate-private: callers outside go through [`Code::parse`].
    pub(crate) const fn from_canonical(bytes: [u8; 5]) -> Self {
        Self { bytes }
    }

    /// The canonical text with the dot, e.g. `"H22.9"`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.bytes).unwrap_or("")
    }

    /// The first character, e.g. `'H'`.
    #[must_use]
    pub fn letter(&self) -> char {
        char::from(self.bytes[0])
    }

    /// The three-character category this code subdivides.
    #[must_use]
    pub fn category(&self) -> Category {
        Category {
            bytes: [self.bytes[0], self.bytes[1], self.bytes[2]],
        }
    }

    /// The fourth character's digit, 0-9.
    #[must_use]
    pub fn subdivision(&self) -> u8 {
        // The constructor guarantees an ASCII digit here.
        b"0123456789"
            .iter()
            .position(|d| *d == self.bytes[4])
            .and_then(|p| u8::try_from(p).ok())
            .unwrap_or(0)
    }

    /// True for a `.8` "Other specified" residual subcategory (PRule 4).
    #[must_use]
    pub fn is_other_specified(&self) -> bool {
        self.bytes[4] == b'8'
    }

    /// True for a `.9` "Unspecified" subcategory (PRule 4).
    #[must_use]
    pub fn is_unspecified(&self) -> bool {
        self.bytes[4] == b'9'
    }

    /// The chapter this code belongs to; see [`Chapter::of_category`].
    #[must_use]
    pub fn chapter(&self) -> Option<Chapter> {
        self.category().chapter()
    }

    /// True when the code belongs to subsidiary Chapter Y or Z, including
    /// overflow categories of those chapters (PRule 7).
    #[must_use]
    pub fn is_subsidiary(&self) -> bool {
        self.chapter().is_some_and(Chapter::is_subsidiary)
    }
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Code {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_with_and_without_dot() {
        let a = Code::parse("H22.9").unwrap();
        let b = Code::parse("H229").unwrap();
        assert_eq!(a, b);
        assert_eq!(a.to_string(), "H22.9");
        assert_eq!(a.letter(), 'H');
        assert_eq!(a.category().as_str(), "H22");
        assert_eq!(a.subdivision(), 9);
        assert!(a.is_unspecified());
        assert!(Code::parse("C47.8").unwrap().is_other_specified());
    }

    #[test]
    fn ordinals_count_from_one() {
        assert_eq!(ordinal(0), "1");
        // Public fields can hold any value, so printing must not overflow.
        assert_eq!(ordinal(usize::MAX), format!("{}+1", usize::MAX));
    }

    #[test]
    fn rejects_bad_input() {
        assert_eq!(
            Code::parse("H2é9").unwrap_err().to_string(),
            "expected a digit at position 3, found 'é'"
        );
        assert_eq!(
            Code::parse("H22-9").unwrap_err().to_string(),
            "expected '.' before the last digit, found '-'"
        );
        assert_eq!(Code::parse(""), Err(ParseError::Length { found: 0 }));
        assert_eq!(Code::parse("H22"), Err(ParseError::Length { found: 3 }));
        assert_eq!(Code::parse("I22.9"), Err(ParseError::Letter { found: 'I' }));
        assert_eq!(Code::parse("h22.9"), Err(ParseError::Letter { found: 'h' }));
        assert_eq!(
            Code::parse("H2X.9"),
            Err(ParseError::Digit {
                position: 2,
                found: 'X'
            })
        );
        assert_eq!(
            Code::parse("H22-9"),
            Err(ParseError::Separator { found: '-' })
        );
        assert_eq!(
            Code::parse("H22.x"),
            Err(ParseError::Digit {
                position: 4,
                found: 'x'
            })
        );
        assert_eq!(
            Code::parse("H22x"),
            Err(ParseError::Digit {
                position: 3,
                found: 'x'
            })
        );
        assert_eq!(Code::parse("Ixx-x"), Err(ParseError::Letter { found: 'I' }));
        assert_eq!(Code::parse("É22.9"), Err(ParseError::Letter { found: 'É' }));
        assert!(Category::parse("H2").is_err());
        assert!(Category::parse("H2é").is_err());
    }

    #[test]
    fn subsidiary_codes() {
        for (text, expected) in [
            ("Y76.7", true),
            ("Z94.2", true),
            ("O28.1", true),  // overflow of Z
            ("O44.1", true),  // overflow of Y
            ("O29.1", false), // overflow of W
            ("O57.1", false), // no known chapter
            ("X40.1", false),
        ] {
            assert_eq!(
                Code::parse(text).unwrap().is_subsidiary(),
                expected,
                "{text}"
            );
        }
    }

    #[test]
    fn category_parts() {
        let c = Category::parse("O28").unwrap();
        assert!(c.is_overflow());
        assert_eq!(c.number(), 28);
        assert_eq!(c.letter(), 'O');
        assert_eq!("K40".parse::<Category>().unwrap().to_string(), "K40");
    }

    #[test]
    fn ordering_preserves_lexical_comparison() {
        let mut v: Vec<Code> = ["H22.9", "A01.1", "H22.1", "H04.2"]
            .iter()
            .map(|s| s.parse().unwrap())
            .collect();
        assert!(Code::parse("M01.1").unwrap() < Code::parse("O01.1").unwrap());
        assert!(Category::parse("M01").unwrap() < Category::parse("O01").unwrap());
        assert!(Code::parse("W38.0").unwrap() < Code::parse("W38.1").unwrap());
        v.sort();
        let s: Vec<String> = v.iter().map(ToString::to_string).collect();
        assert_eq!(s, ["A01.1", "H04.2", "H22.1", "H22.9"]);
    }
}
