//! OPCS-4: the OPCS Classification of Interventions and Procedures, the UK
//! clinical coding standard for operations, procedures, and interventions in
//! the NHS.
//!
//! This crate implements the structural rules of OPCS-4 as set out in the
//! *National Clinical Coding Standards OPCS-4 (2026)* (for OPCS-4.11), as
//! distilled in this repository's `spec/`:
//!
//! - [`Code`] and [`Category`]: parse and validate `H22.9` / `H22`
//!   (spec/01-code-structure.md).
//! - [`Chapter`]: the 24 chapters, their published ranges, and the overflow
//!   `O` categories (spec/02-chapters.md).
//! - [`check_sequence`]: sequencing and usage rules for an episode's codes —
//!   subsidiary Chapters Y/Z, retired and paused codes, laterality, extended categories
//!   (spec/03-sequencing.md).
//! - [`standards`]: the Index of Standards, for citation (spec/04-standards.md).
//! - [`Classification`]: load the code titles from your own OPCS-4 release
//!   file (spec/05-release-file.md).
//!
//! It ships **no** classification content (code titles); OPCS-4 releases
//! are distributed by NHS England via TRUD.
//!
//! ```
//! use opcs_core::{check_sequence_str, Chapter, Code, Rule};
//!
//! let code: Code = "W20.1".parse()?;
//! assert_eq!(code.chapter(), Some(Chapter::W));
//!
//! // Z codes must never be primary (PRule 7).
//! let findings = check_sequence_str(&["Z94.3", "W20.1"]).map_err(|(_, e)| e)?;
//! assert_eq!(findings[0].rule, Rule::SubsidiaryInPrimaryPosition);
//! # Ok::<(), opcs_core::ParseError>(())
//! ```
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod chapter;
mod classification;
mod code;
mod extended;
mod laterality;
mod sequence;
pub mod standards;
mod standards_data;
pub mod status;

/// The README's example, compiled and run as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}

pub use chapter::{CategoryRange, Chapter, ChapterKind};
pub use classification::{Classification, LoadError};
pub use code::{Category, Code, ParseError};
pub use laterality::{is_laterality_code, Laterality};
pub use sequence::{check_sequence, check_sequence_str, Finding, Rule, Severity};
