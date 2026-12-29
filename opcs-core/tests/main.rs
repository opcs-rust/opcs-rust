//! Integration tests: one binary; each suite is a module.
#![forbid(unsafe_code)]
#![expect(
    clippy::unwrap_used,
    reason = "test helpers read the repo checkout; failing loudly is the point"
)]

mod no_panic;
mod published_data;
mod release_file;
mod spec_citations;
