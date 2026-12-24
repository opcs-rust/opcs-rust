//! Lookup over the NCCS OPCS-4 (2026) Index of Standards, per
//! spec/04-standards.md.

pub use crate::standards_data::{APPENDIX_1, STANDARDS, Standard};

use crate::chapter::Chapter;

/// The kind of a standard, from its identifier prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum StandardKind {
    /// `PRule`: a rule of OPCS-4.
    Rule,
    /// `PConvention`: a convention of OPCS-4.
    Convention,
    /// `PGCS`: a general coding standard.
    General,
    /// `PChS` + letter: a chapter-level standard.
    Chapter(Chapter),
    /// `PCS` + letter: a coding standard within a chapter.
    Coding(Chapter),
}

impl Standard {
    /// The kind of standard, from the identifier prefix. `None` for
    /// [`APPENDIX_1`], which is not a numbered standard.
    #[must_use]
    pub fn kind(&self) -> Option<StandardKind> {
        kind_of(self.id)
    }
}

fn chapter_after(id: &str, prefix: &str) -> Option<Chapter> {
    id.strip_prefix(prefix)?
        .chars()
        .next()
        .and_then(Chapter::from_letter)
}

fn kind_of(id: &str) -> Option<StandardKind> {
    if id.starts_with("PRule") {
        Some(StandardKind::Rule)
    } else if id.starts_with("PConvention") {
        Some(StandardKind::Convention)
    } else if id.starts_with("PGCS") {
        Some(StandardKind::General)
    } else if id.starts_with("PChS") {
        chapter_after(id, "PChS").map(StandardKind::Chapter)
    } else {
        chapter_after(id, "PCS").map(StandardKind::Coding)
    }
}

/// Look a standard up by identifier. Whitespace is ignored, so `"PRule 7"`
/// and `"PRule7"` both match; case is significant. `"Appendix 1"` finds
/// [`APPENDIX_1`], so every [`crate::Rule::standard`] can be looked up.
#[must_use]
pub fn standard(id: &str) -> Option<&'static Standard> {
    let key: String = id.chars().filter(|c| !c.is_whitespace()).collect();
    if key == "Appendix1" {
        return Some(&APPENDIX_1);
    }
    STANDARDS.iter().find(|s| s.id == key)
}

/// The standards that belong to a chapter (chapter-level and coding
/// standards), in publication order.
pub fn standards_for_chapter(chapter: Chapter) -> impl Iterator<Item = &'static Standard> {
    STANDARDS.iter().filter(move |s| {
        matches!(s.kind(), Some(StandardKind::Chapter(c) | StandardKind::Coding(c)) if c == chapter)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn table_is_well_formed() {
        assert_eq!(STANDARDS.len(), 171);
        let ids: BTreeSet<&str> = STANDARDS.iter().map(|s| s.id).collect();
        assert_eq!(ids.len(), STANDARDS.len(), "duplicate identifiers");
        for s in STANDARDS {
            assert!(s.kind().is_some(), "{}", s.id);
            assert!(!s.title.is_empty() && !s.title.contains(".."), "{}", s.id);
            assert!((19..=204).contains(&s.page), "{}", s.id);
        }
    }

    #[test]
    fn lookups() {
        assert_eq!(
            standard("PRule 7").unwrap().title,
            "Subsidiary Chapters Y and Z"
        );
        assert_eq!(standard("PGCS14").unwrap().page, 50);
        assert_eq!(
            standard("PCSZ2").unwrap().kind(),
            Some(StandardKind::Coding(Chapter::Z))
        );
        assert_eq!(
            standard("PChSK2").unwrap().kind(),
            Some(StandardKind::Chapter(Chapter::K))
        );
        assert_eq!(standard("PRule13").unwrap().page, 28);
        assert!(standard("PCSA2").is_none());
        assert!(standard("prule7").is_none());
        assert!(standards_for_chapter(Chapter::Z).count() >= 3);
        assert_eq!(standards_for_chapter(Chapter::F).count(), 0);
        assert_eq!(kind_of("Nope"), None);
        for id in ["Appendix 1", "Appendix1"] {
            assert_eq!(standard(id), Some(&APPENDIX_1));
        }
        assert_eq!(APPENDIX_1.kind(), None);
    }

    #[test]
    fn every_rule_cites_a_real_standard() {
        use crate::sequence::Rule;
        for r in [
            Rule::SubsidiaryInPrimaryPosition,
            Rule::MethodAfterSite,
            Rule::Retired,
            Rule::Paused,
            Rule::LateralityWithHeart,
            Rule::UnknownOverflowCategory,
            Rule::ExtendedCategoryResidual,
            Rule::ConversionFromInPrimaryPosition,
        ] {
            assert!(standard(r.standard()).is_some(), "{r:?}");
        }
    }
}
