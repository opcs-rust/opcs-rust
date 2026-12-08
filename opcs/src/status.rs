//! Codes that must not be used (retired) or need checking before use
//! (paused), per spec/03-sequencing.md rules 3-4.

use crate::code::Code;

/// Four-character codes retired from OPCS-4 (PRule 6, NCCS OPCS-4 2025).
pub const RETIRED_CODES: &[&str] = &[
    "G80.2", "L99.1", "M06.4", "M16.4", "M28.1", "M28.2", "M28.3", "P15.3", "X15.3",
];

/// Three-character categories retired from OPCS-4 (PRule 6): every code in
/// them is retired.
pub const RETIRED_CATEGORIES: &[&str] = &["R03", "X63", "X64"];

/// Procedures whose use is paused following the Independent Medicines and
/// Medical Devices Safety Review (NCCS OPCS-4 2025, Appendix 1). They may still
/// be performed exceptionally; coders are advised to confirm with the
/// responsible consultant before assigning them.
pub const PAUSED_CODES: &[&str] = &[
    "M53.3", "M53.6", "M57.1", "P23.6", "P23.7", "P24.6", "Q54.6",
];

/// True when the code, or its whole category, is retired (PRule 6).
#[must_use]
pub fn is_retired(code: Code) -> bool {
    RETIRED_CODES.contains(&code.as_str()) || RETIRED_CATEGORIES.contains(&code.category().as_str())
}

/// True when the code is a paused procedure (Appendix 1).
#[must_use]
pub fn is_paused(code: Code) -> bool {
    PAUSED_CODES.contains(&code.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_parse_and_classify() {
        for s in RETIRED_CODES {
            assert!(is_retired(Code::parse(s).unwrap()), "{s}");
        }
        for s in PAUSED_CODES {
            let c = Code::parse(s).unwrap();
            assert!(is_paused(c) && !is_retired(c), "{s}");
        }
        assert!(is_retired(Code::parse("R03.1").unwrap()));
        assert!(is_retired(Code::parse("X64.9").unwrap()));
        assert!(!is_retired(Code::parse("X65.1").unwrap()));
    }
}
