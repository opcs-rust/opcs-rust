//! Laterality of operation (Z94), per spec/03-sequencing.md rule 5 and
//! NCCS PCSZ2.

use crate::code::Code;

/// The laterality codes in category Z94 that NCCS OPCS-4 (2025) uses in its
/// examples.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Laterality {
    /// `Z94.1` Bilateral operation.
    Bilateral,
    /// `Z94.2` Right sided operation.
    Right,
    /// `Z94.3` Left sided operation.
    Left,
}

impl Laterality {
    /// The code text, e.g. `"Z94.2"`.
    #[must_use]
    pub const fn code_str(self) -> &'static str {
        match self {
            Self::Bilateral => "Z94.1",
            Self::Right => "Z94.2",
            Self::Left => "Z94.3",
        }
    }

    /// The code as a [`Code`].
    #[must_use]
    pub const fn code(self) -> Code {
        Code::from_canonical(match self {
            Self::Bilateral => *b"Z94.1",
            Self::Right => *b"Z94.2",
            Self::Left => *b"Z94.3",
        })
    }

    /// The laterality a code records, if it is one of `Z94.1`-`Z94.3`.
    #[must_use]
    pub fn from_code(code: Code) -> Option<Self> {
        [Self::Bilateral, Self::Right, Self::Left]
            .into_iter()
            .find(|l| l.code_str() == code.as_str())
    }
}

/// True for any code in category Z94 Laterality of operation.
#[must_use]
pub fn is_laterality_code(code: Code) -> bool {
    code.category().as_str() == "Z94"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        for l in [Laterality::Bilateral, Laterality::Right, Laterality::Left] {
            assert_eq!(Laterality::from_code(l.code()), Some(l));
            assert!(is_laterality_code(l.code()));
        }
        assert_eq!(Laterality::from_code(Code::parse("Z94.9").unwrap()), None);
        assert!(!is_laterality_code(Code::parse("Z49.4").unwrap()));
    }
}
