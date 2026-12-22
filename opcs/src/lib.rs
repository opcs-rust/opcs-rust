//! OPCS-4: the OPCS Classification of Interventions and Procedures, the UK
//! clinical coding standard for operations, procedures, and interventions in
//! the NHS.
//!
//! This crate holds no logic (spec/08 rule 2). It re-exports
//! [`opcs-core`](https://docs.rs/opcs-core) at its root, and the rest of the
//! family behind features:
//!
//! | Feature  | Module      | Crate       |
//! |----------|-------------|-------------|
//! | (always) | the root    | `opcs-core` |
//! | `fake`   | `opcs::fake` | `opcs-fake` |
//! | `cli`    | `opcs::cli`  | `opcs-cli`  |
//!
//! `full` turns on both. To install the `opcs` command, install `opcs-cli`.
//!
//! ```
//! # #[cfg(feature = "fake")]
//! # {
//! // With the `fake` feature.
//! let episode = opcs::fake::Faker::with_seed(42).episode();
//! assert!(opcs::check_sequence(&episode).is_empty());
//! # }
//! ```
//!
//! It ships **no** classification content (code titles); OPCS-4 releases
//! are distributed by NHS England via TRUD.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub use opcs_core::*;

#[cfg(feature = "cli")]
pub use opcs_cli as cli;
#[cfg(feature = "fake")]
pub use opcs_fake as fake;

/// The README's example, compiled and run as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}
