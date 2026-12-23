//! The 24 chapters of OPCS-4 and the overflow-category map, per
//! spec/02-chapters.md.

use core::fmt;

use crate::code::Category;

/// What a chapter classifies (PRule 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ChapterKind {
    /// A body-system chapter: A–T and V–W (20 chapters).
    BodySystem,
    /// Chapter U: diagnostic imaging, testing and rehabilitation.
    DiagnosticImagingTestingRehabilitation,
    /// Chapter X: miscellaneous operations covering multiple systems.
    Miscellaneous,
    /// Chapter Y: subsidiary classification of methods of operation.
    SubsidiaryMethods,
    /// Chapter Z: subsidiary classification of sites (and laterality) of operation.
    SubsidiarySites,
}

/// An inclusive run of categories sharing one letter, e.g. `O37-O41`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CategoryRange {
    /// The category letter.
    pub letter: char,
    /// First category number in the run.
    pub first: u8,
    /// Last category number in the run.
    pub last: u8,
}

impl CategoryRange {
    const fn new(letter: char, first: u8, last: u8) -> Self {
        Self {
            letter,
            first,
            last,
        }
    }

    /// True when `category` falls inside this run.
    #[must_use]
    pub fn contains(&self, category: Category) -> bool {
        category.letter() == self.letter && (self.first..=self.last).contains(&category.number())
    }
}

impl fmt::Display for CategoryRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.first == self.last {
            write!(f, "{}{:02}", self.letter, self.first)
        } else {
            write!(
                f,
                "{}{:02}-{}{:02}",
                self.letter, self.first, self.letter, self.last
            )
        }
    }
}

/// One of the 24 OPCS-4 chapters (PRule 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Chapter {
    /// Nervous System.
    A,
    /// Endocrine System and Breast.
    B,
    /// Eye.
    C,
    /// Ear.
    D,
    /// Respiratory Tract.
    E,
    /// Mouth.
    F,
    /// Upper Digestive Tract.
    G,
    /// Lower Digestive Tract.
    H,
    /// Other Abdominal Organs – Principally Digestive.
    J,
    /// Heart.
    K,
    /// Arteries and Veins.
    L,
    /// Urinary.
    M,
    /// Male Genital Organs.
    N,
    /// Lower Female Genital Tract.
    P,
    /// Upper Female Genital Tract.
    Q,
    /// Female Genital Tract Associated with Pregnancy, Childbirth and Puerperium.
    R,
    /// Skin.
    S,
    /// Soft Tissue.
    T,
    /// Diagnostic Imaging, Testing and Rehabilitation.
    U,
    /// Bones and Joints of Skull and Spine.
    V,
    /// Other Bones and Joints.
    W,
    /// Miscellaneous Operations.
    X,
    /// Subsidiary Classification of Methods of Operation.
    Y,
    /// Subsidiary Classification of Sites of Operation.
    Z,
}

// OPCS-4.11 ranges from the NCCS and Tabular List (spec/02 rule 2).
const A_R: &[CategoryRange] = &[CategoryRange::new('A', 1, 84)];
const B_R: &[CategoryRange] = &[CategoryRange::new('B', 1, 45)];
const C_R: &[CategoryRange] = &[CategoryRange::new('C', 1, 92)];
const D_R: &[CategoryRange] = &[CategoryRange::new('D', 1, 28)];
const E_R: &[CategoryRange] = &[CategoryRange::new('E', 1, 98)];
const F_R: &[CategoryRange] = &[CategoryRange::new('F', 1, 67)];
const G_R: &[CategoryRange] = &[CategoryRange::new('G', 1, 84)];
const H_R: &[CategoryRange] = &[CategoryRange::new('H', 1, 74)];
const J_R: &[CategoryRange] = &[CategoryRange::new('J', 1, 79)];
const K_R: &[CategoryRange] = &[CategoryRange::new('K', 1, 79)];
const L_R: &[CategoryRange] = &[
    CategoryRange::new('L', 1, 99),
    CategoryRange::new('O', 1, 5),
    CategoryRange::new('O', 15, 15),
    CategoryRange::new('O', 20, 20),
    CategoryRange::new('O', 54, 54),
    CategoryRange::new('O', 56, 56),
];
const M_R: &[CategoryRange] = &[CategoryRange::new('M', 1, 92)];
const N_R: &[CategoryRange] = &[CategoryRange::new('N', 1, 35)];
const P_R: &[CategoryRange] = &[CategoryRange::new('P', 1, 33)];
const Q_R: &[CategoryRange] = &[CategoryRange::new('Q', 1, 63)];
const R_R: &[CategoryRange] = &[CategoryRange::new('R', 1, 44)];
const S_R: &[CategoryRange] = &[CategoryRange::new('S', 1, 70)];
const T_R: &[CategoryRange] = &[CategoryRange::new('T', 1, 98)];
const U_R: &[CategoryRange] = &[CategoryRange::new('U', 1, 54)];
const V_R: &[CategoryRange] = &[CategoryRange::new('V', 1, 71)];
const W_R: &[CategoryRange] = &[
    CategoryRange::new('W', 1, 99),
    CategoryRange::new('O', 6, 10),
    CategoryRange::new('O', 17, 19),
    CategoryRange::new('O', 21, 27),
    CategoryRange::new('O', 29, 29),
    CategoryRange::new('O', 32, 32),
    CategoryRange::new('O', 35, 35),
    CategoryRange::new('O', 37, 41),
    CategoryRange::new('O', 49, 49),
    CategoryRange::new('O', 51, 51),
    CategoryRange::new('O', 55, 55),
];
const X_R: &[CategoryRange] = &[CategoryRange::new('X', 1, 98)];
const Y_R: &[CategoryRange] = &[
    CategoryRange::new('Y', 1, 99),
    CategoryRange::new('O', 44, 44),
    CategoryRange::new('O', 48, 48),
];
const Z_R: &[CategoryRange] = &[
    CategoryRange::new('Z', 1, 99),
    CategoryRange::new('O', 11, 14),
    CategoryRange::new('O', 16, 16),
    CategoryRange::new('O', 28, 28),
    CategoryRange::new('O', 30, 31),
    CategoryRange::new('O', 33, 34),
    CategoryRange::new('O', 36, 36),
    CategoryRange::new('O', 42, 43),
    CategoryRange::new('O', 45, 47),
    CategoryRange::new('O', 50, 50),
    CategoryRange::new('O', 52, 53),
];

/// The chapters that own overflow categories (PRule 5).
const OVERFLOW_OWNERS: [Chapter; 4] = [Chapter::L, Chapter::W, Chapter::Y, Chapter::Z];

impl Chapter {
    /// All 24 chapters in classification order.
    pub const ALL: [Self; 24] = [
        Self::A,
        Self::B,
        Self::C,
        Self::D,
        Self::E,
        Self::F,
        Self::G,
        Self::H,
        Self::J,
        Self::K,
        Self::L,
        Self::M,
        Self::N,
        Self::P,
        Self::Q,
        Self::R,
        Self::S,
        Self::T,
        Self::U,
        Self::V,
        Self::W,
        Self::X,
        Self::Y,
        Self::Z,
    ];

    /// The chapter letter.
    #[must_use]
    pub const fn letter(self) -> char {
        match self {
            Self::A => 'A',
            Self::B => 'B',
            Self::C => 'C',
            Self::D => 'D',
            Self::E => 'E',
            Self::F => 'F',
            Self::G => 'G',
            Self::H => 'H',
            Self::J => 'J',
            Self::K => 'K',
            Self::L => 'L',
            Self::M => 'M',
            Self::N => 'N',
            Self::P => 'P',
            Self::Q => 'Q',
            Self::R => 'R',
            Self::S => 'S',
            Self::T => 'T',
            Self::U => 'U',
            Self::V => 'V',
            Self::W => 'W',
            Self::X => 'X',
            Self::Y => 'Y',
            Self::Z => 'Z',
        }
    }

    /// The chapter whose letter is `c`. `I` and `O` name no chapter
    /// (`O` is the overflow letter; use [`Chapter::of_category`]).
    #[must_use]
    pub fn from_letter(c: char) -> Option<Self> {
        Self::ALL.into_iter().find(|ch| ch.letter() == c)
    }

    /// The chapter title as published.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::A => "Nervous System",
            Self::B => "Endocrine System and Breast",
            Self::C => "Eye",
            Self::D => "Ear",
            Self::E => "Respiratory Tract",
            Self::F => "Mouth",
            Self::G => "Upper Digestive Tract",
            Self::H => "Lower Digestive Tract",
            Self::J => "Other Abdominal Organs – Principally Digestive",
            Self::K => "Heart",
            Self::L => "Arteries and Veins",
            Self::M => "Urinary",
            Self::N => "Male Genital Organs",
            Self::P => "Lower Female Genital Tract",
            Self::Q => "Upper Female Genital Tract",
            Self::R => "Female Genital Tract Associated with Pregnancy, Childbirth and Puerperium",
            Self::S => "Skin",
            Self::T => "Soft Tissue",
            Self::U => "Diagnostic Imaging, Testing and Rehabilitation",
            Self::V => "Bones and Joints of Skull and Spine",
            Self::W => "Other Bones and Joints",
            Self::X => "Miscellaneous Operations",
            Self::Y => "Subsidiary Classification of Methods of Operation",
            Self::Z => "Subsidiary Classification of Sites of Operation",
        }
    }

    /// What the chapter classifies (PRule 3).
    #[must_use]
    pub const fn kind(self) -> ChapterKind {
        match self {
            Self::U => ChapterKind::DiagnosticImagingTestingRehabilitation,
            Self::X => ChapterKind::Miscellaneous,
            Self::Y => ChapterKind::SubsidiaryMethods,
            Self::Z => ChapterKind::SubsidiarySites,
            _ => ChapterKind::BodySystem,
        }
    }

    /// True for subsidiary Chapters Y and Z, whose codes may only be coded in
    /// a secondary position (PRule 7).
    #[must_use]
    pub const fn is_subsidiary(self) -> bool {
        matches!(self, Self::Y | Self::Z)
    }

    /// The published OPCS-4.11 ranges, including overflow categories.
    /// All chapters have ranges in this edition (spec/02 rule 2).
    ///
    /// These describe OPCS-4.11. A later release can add categories, so the
    /// ranges are informative; membership of a real code is decided by a
    /// loaded [`crate::Classification`].
    #[must_use]
    pub const fn published_ranges(self) -> Option<&'static [CategoryRange]> {
        Some(match self {
            Self::A => A_R,
            Self::B => B_R,
            Self::C => C_R,
            Self::D => D_R,
            Self::E => E_R,
            Self::F => F_R,
            Self::G => G_R,
            Self::H => H_R,
            Self::J => J_R,
            Self::K => K_R,
            Self::L => L_R,
            Self::M => M_R,
            Self::N => N_R,
            Self::P => P_R,
            Self::Q => Q_R,
            Self::R => R_R,
            Self::S => S_R,
            Self::T => T_R,
            Self::U => U_R,
            Self::V => V_R,
            Self::W => W_R,
            Self::X => X_R,
            Self::Y => Y_R,
            Self::Z => Z_R,
        })
    }

    /// The chapter a category belongs to (spec/02 rule 3).
    ///
    /// A non-overflow category belongs to the chapter of its letter. An
    /// overflow category (`Onn`) belongs to whichever of Chapters L, W, Y,
    /// or Z lists it; an overflow number none of them lists returns `None`.
    #[must_use]
    pub fn of_category(category: Category) -> Option<Self> {
        if !category.is_overflow() {
            return Self::from_letter(category.letter());
        }
        OVERFLOW_OWNERS.into_iter().find(|ch| {
            ch.published_ranges()
                .is_some_and(|rs| rs.iter().any(|r| r.contains(category)))
        })
    }
}

impl fmt::Display for Chapter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Chapter {} {}", self.letter(), self.title())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cat(s: &str) -> Category {
        Category::parse(s).unwrap()
    }

    #[test]
    fn twenty_four_chapters_twenty_body_systems() {
        assert_eq!(Chapter::ALL.len(), 24);
        let body = Chapter::ALL
            .iter()
            .filter(|c| c.kind() == ChapterKind::BodySystem)
            .count();
        assert_eq!(body, 20);
        assert!(Chapter::from_letter('I').is_none());
        assert!(Chapter::from_letter('O').is_none());
        for c in Chapter::ALL {
            assert_eq!(Chapter::from_letter(c.letter()), Some(c));
        }
    }

    #[test]
    fn every_overflow_category_o01_to_o56_has_exactly_one_owner() {
        for n in 1..=56u8 {
            let c = cat(&format!("O{n:02}"));
            let owners: Vec<Chapter> = OVERFLOW_OWNERS
                .into_iter()
                .filter(|ch| ch.published_ranges().unwrap().iter().any(|r| r.contains(c)))
                .collect();
            assert_eq!(owners.len(), 1, "O{n:02} owners: {owners:?}");
        }
        assert_eq!(Chapter::of_category(cat("O57")), None);
        assert_eq!(Chapter::of_category(cat("O00")), None);
    }

    #[test]
    fn overflow_examples_from_the_standards() {
        // PRule 5: "O28.1 Artery Basilar site (Z)".
        assert_eq!(Chapter::of_category(cat("O28")), Some(Chapter::Z));
        assert_eq!(cat("O54").chapter(), Some(Chapter::L));
        assert_eq!(cat("O55").chapter(), Some(Chapter::W));
        assert_eq!(cat("O56").chapter(), Some(Chapter::L));
        assert_eq!(Chapter::of_category(cat("O01")), Some(Chapter::L));
        assert_eq!(Chapter::of_category(cat("O18")), Some(Chapter::W));
        assert_eq!(Chapter::of_category(cat("O44")), Some(Chapter::Y));
        assert_eq!(Chapter::of_category(cat("H22")), Some(Chapter::H));
    }

    #[test]
    fn display() {
        assert_eq!(Chapter::K.to_string(), "Chapter K Heart");
        assert_eq!(CategoryRange::new('O', 37, 41).to_string(), "O37-O41");
        assert_eq!(CategoryRange::new('O', 29, 29).to_string(), "O29");
        assert_eq!(
            Chapter::F.published_ranges().unwrap()[0].to_string(),
            "F01-F67"
        );
    }
}
