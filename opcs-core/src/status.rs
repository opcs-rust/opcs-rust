//! Codes that must not be used (retired) or need checking before use
//! (paused), per spec/03-sequencing.md rules 3-4.

use crate::code::Code;

/// Four-character codes retired from OPCS-4 (PRule 6, NCCS OPCS-4 2026, and
/// H07.3 from the OPCS-4.11 Tabular List; spec/03 rule 3).
pub const RETIRED_CODES: &[&str] = &[
    "E63.2", "E63.3", "E63.4", "G80.2", "G80.3", "H05.2", "H06.1", "H06.3", "H06.5", "H07.3",
    "H07.5", "H08.2", "H08.3", "H08.6", "H09.6", "H10.1", "H10.6", "H11.6", "H30.3", "H30.4",
    "H30.5", "H44.3", "L74.1", "L99.1", "M06.4", "M10.5", "M11.2", "M11.3", "M16.4", "M21.1",
    "M28.1", "M28.2", "M28.3", "M30.4", "P15.3", "Q35.4", "Q36.2", "R40.2", "T46.1", "X15.3",
    "X35.1", "Y76.1", "Y76.2", "Y76.3", "Y76.4", "Y76.6",
];

/// Three-character categories retired from OPCS-4 (PRule 6): every code in
/// them is retired.
pub const RETIRED_CATEGORIES: &[&str] = &[
    "H68", "H69", "H70", "J17", "J53", "J74", "M27", "R03", "X63", "X64",
];

/// Procedures whose use is paused following the Independent Medicines and
/// Medical Devices Safety Review (NCCS OPCS-4 2026, Appendix 1). They may still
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
        assert_eq!(RETIRED_CODES.len(), 46);
        assert_eq!(RETIRED_CATEGORIES.len(), 10);
        assert!(!is_retired(Code::parse("V13.1").unwrap()));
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
