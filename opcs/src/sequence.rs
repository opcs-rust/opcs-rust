//! Checks on an ordered list of codes for one episode, per
//! spec/03-sequencing.md.

use core::fmt;

use crate::chapter::Chapter;
use crate::code::Code;
use crate::laterality::is_laterality_code;
use crate::status::{is_paused, is_retired};

/// How a finding should be treated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    /// The standards say the code may be valid but needs checking.
    Warning,
    /// The standards forbid this.
    Error,
}

/// The rule a [`Finding`] reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Rule {
    /// A Chapter Y or Z code is in the primary (first) position
    /// (spec/03 rule 1; PRule 7, PChSZ1).
    SubsidiaryInPrimaryPosition,
    /// A Chapter Y code follows a Chapter Z code attached to the same
    /// procedure (spec/03 rule 2; PGCS14).
    MethodAfterSite,
    /// A retired code or category is used (spec/03 rule 3; PRule 6).
    Retired,
    /// A paused procedure is used (spec/03 rule 4; Appendix 1).
    Paused,
    /// A Z94 laterality code is attached to a Chapter K procedure
    /// (spec/03 rule 5; PCSZ2, PChSK2).
    LateralityWithHeart,
    /// An overflow code whose chapter the 2026 standards do not list, so the
    /// other checks cannot place it (spec/03 rule 6).
    UnknownOverflowCategory,
    /// An extended category uses .8 or .9 (spec/03 rule 7, PRule 5).
    ExtendedCategoryResidual,
}

impl Rule {
    /// The NCCS standard identifier the rule comes from, for citation.
    #[must_use]
    pub const fn standard(self) -> &'static str {
        match self {
            Self::SubsidiaryInPrimaryPosition => "PRule7",
            Self::MethodAfterSite => "PGCS14",
            Self::Retired => "PRule6",
            Self::Paused => "Appendix 1",
            Self::LateralityWithHeart => "PCSZ2",
            Self::UnknownOverflowCategory | Self::ExtendedCategoryResidual => "PRule5",
        }
    }

    /// How a finding of this rule should be treated.
    #[must_use]
    pub const fn severity(self) -> Severity {
        match self {
            Self::Paused | Self::UnknownOverflowCategory => Severity::Warning,
            _ => Severity::Error,
        }
    }
}

/// One problem found in a code sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Finding {
    /// Zero-based position of the offending code in the input.
    pub index: usize,
    /// The offending code.
    pub code: Code,
    /// The rule it breaks.
    pub rule: Rule,
}

impl Finding {
    /// Shorthand for `self.rule.severity()`.
    #[must_use]
    pub const fn severity(&self) -> Severity {
        self.rule.severity()
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let what = match self.rule {
            Rule::SubsidiaryInPrimaryPosition => {
                "Chapter Y and Z codes must only be coded in a secondary position"
            }
            Rule::MethodAfterSite => {
                "a Chapter Y code must precede the Chapter Z codes of the same procedure"
            }
            Rule::Retired => "retired codes and categories must not be used",
            Rule::Paused => {
                "paused procedure: confirm with the responsible consultant before assigning"
            }
            Rule::LateralityWithHeart => {
                "Z94 laterality must not be assigned in addition to Chapter K procedures"
            }
            Rule::UnknownOverflowCategory => {
                "overflow category not listed under any chapter in NCCS OPCS-4 (2026)"
            }
            Rule::ExtendedCategoryResidual => "only the principal category may use .8 or .9",
        };
        let level = match self.severity() {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        write!(
            f,
            "{level}: {} (position {}): {what} [{}]",
            self.code,
            self.index,
            self.rule.standard()
        )
    }
}

/// Check an episode's codes, in recorded order, against the sequencing and
/// usage rules of spec/03. Findings come back ordered by `index`, then by
/// rule in the order spec/03 lists them, so output is deterministic.
///
/// The sequence is read as groups: each code from Chapters A–X opens a group,
/// and the Y and Z codes after it belong to it (PConvention 2, PChSZ1).
#[must_use]
pub fn check_sequence(codes: &[Code]) -> Vec<Finding> {
    let mut findings = Vec::new();
    // Chapter of the code that opened the current group, and whether a Z code
    // has been seen in it yet.
    let mut primary: Option<Chapter> = None;
    let mut seen_site = false;

    for (index, &code) in codes.iter().enumerate() {
        let mut push = |rule| findings.push(Finding { index, code, rule });
        let chapter = code.chapter();
        match chapter {
            None => push(Rule::UnknownOverflowCategory),
            Some(ch) if !ch.is_subsidiary() => {
                primary = Some(ch);
                seen_site = false;
            }
            Some(ch) => {
                if index == 0 {
                    push(Rule::SubsidiaryInPrimaryPosition);
                }
                if ch == Chapter::Y && seen_site {
                    push(Rule::MethodAfterSite);
                }
                if ch == Chapter::Z {
                    seen_site = true;
                }
                if primary == Some(Chapter::K) && is_laterality_code(code) {
                    push(Rule::LateralityWithHeart);
                }
            }
        }
        if is_retired(code) {
            push(Rule::Retired);
        }
        if is_paused(code) {
            push(Rule::Paused);
        }
        if (code.is_other_specified() || code.is_unspecified())
            && code.category().principal().is_some()
        {
            push(Rule::ExtendedCategoryResidual);
        }
    }
    findings
}

/// Parse each string with [`Code::parse`] and then run [`check_sequence`].
///
/// # Errors
///
/// Returns the index and error of the first string that does not parse.
pub fn check_sequence_str<S: AsRef<str>>(
    codes: &[S],
) -> Result<Vec<Finding>, (usize, crate::ParseError)> {
    let parsed = codes
        .iter()
        .enumerate()
        .map(|(i, s)| Code::parse(s.as_ref()).map_err(|e| (i, e)))
        .collect::<Result<Vec<Code>, _>>()?;
    Ok(check_sequence(&parsed))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(codes: &[&str]) -> Vec<(usize, Rule)> {
        check_sequence_str(codes)
            .unwrap()
            .into_iter()
            .map(|f| (f.index, f.rule))
            .collect()
    }

    #[test]
    fn worked_examples_from_the_standards_are_clean() {
        // PCSZ1 examples.
        assert!(rules(&["A30.2", "Z03.6", "Z94.2"]).is_empty());
        assert!(rules(&["W20.1", "Z70.5", "Z94.3"]).is_empty());
        // PCSZ2: arthroscopic acromioplasty right shoulder.
        assert!(rules(&["O29.1", "Y76.7", "W84.4", "Z81.2", "Z94.2"]).is_empty());
        // PCSZ2: three lesions, three groups.
        assert!(rules(&[
            "S08.3", "Z47.3", "Z94.2", "D02.1", "S06.3", "Z94.3", "S11.1", "Z49.5", "Z94.2"
        ])
        .is_empty());
        // H09.4 alone (PConvention 3).
        assert!(rules(&["H09.4"]).is_empty());
        let empty: [&str; 0] = [];
        assert!(rules(&empty).is_empty());
    }

    #[test]
    fn subsidiary_first() {
        assert_eq!(
            rules(&["Z94.2", "B28.3"]),
            [(0, Rule::SubsidiaryInPrimaryPosition)]
        );
        assert_eq!(rules(&["Y76.7"]), [(0, Rule::SubsidiaryInPrimaryPosition)]);
        // O28 is a Chapter Z overflow category.
        assert_eq!(rules(&["O28.1"]), [(0, Rule::SubsidiaryInPrimaryPosition)]);
    }

    #[test]
    fn method_after_site() {
        assert_eq!(
            rules(&["W84.4", "Z81.2", "Y76.7"]),
            [(2, Rule::MethodAfterSite)]
        );
        // A new primary resets the group.
        assert!(rules(&["W84.4", "Z81.2", "W20.1", "Y76.7"]).is_empty());
    }

    #[test]
    fn retired_and_paused() {
        assert_eq!(
            rules(&["Y76.1", "H68.9", "G80.3"]),
            [
                (0, Rule::SubsidiaryInPrimaryPosition),
                (0, Rule::Retired),
                (1, Rule::Retired),
                (2, Rule::Retired)
            ]
        );
        assert_eq!(rules(&["G80.2"]), [(0, Rule::Retired)]);
        assert_eq!(rules(&["A01.1", "X63.1"]), [(1, Rule::Retired)]);
        let f = check_sequence_str(&["M53.3"]).unwrap();
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].severity(), Severity::Warning);
    }

    #[test]
    fn extended_categories_and_ordering() {
        assert!(rules(&["E02.8", "E07.1", "K57.9", "O55.1"]).is_empty());
        assert_eq!(
            rules(&["O48.8", "E07.9", "K62.8", "O55.9"]),
            [
                (0, Rule::SubsidiaryInPrimaryPosition),
                (0, Rule::ExtendedCategoryResidual),
                (1, Rule::ExtendedCategoryResidual),
                (2, Rule::ExtendedCategoryResidual),
                (3, Rule::ExtendedCategoryResidual)
            ]
        );
    }

    #[test]
    fn laterality_with_heart() {
        assert_eq!(rules(&["K40.1", "Z94.2"]), [(1, Rule::LateralityWithHeart)]);
        assert!(rules(&["K40.1", "Z94.2", "M10.4", "Z94.2"]).len() == 1);
        assert!(rules(&["M10.4", "Z94.2"]).is_empty());
    }

    #[test]
    fn unknown_overflow() {
        let f = check_sequence_str(&["O99.1"]).unwrap();
        assert_eq!(f[0].rule, Rule::UnknownOverflowCategory);
        assert_eq!(f[0].severity(), Severity::Warning);
    }

    #[test]
    fn parse_error_reports_index() {
        let e = check_sequence_str(&["H22.9", "nope"]).unwrap_err();
        assert_eq!(e.0, 1);
    }

    #[test]
    fn display() {
        let f = check_sequence_str(&["Z94.2"]).unwrap();
        assert_eq!(
            f[0].to_string(),
            "error: Z94.2 (position 0): Chapter Y and Z codes must only be coded in a secondary position [PRule7]"
        );
    }
}
