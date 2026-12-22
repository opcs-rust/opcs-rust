//! Synthetic OPCS-4 coded episodes, for tests and demonstrations, per
//! spec/07-fake.md.
//!
//! Codes are structurally plausible but may not exist in any OPCS-4 release,
//! and an episode carries no clinical meaning (spec/07 rule 1).
//!
//! ```
//! use opcs_fake::Faker;
//!
//! let mut faker = Faker::with_seed(42);
//! let episode = faker.episode();
//! assert!(opcs_core::check_sequence(&episode).is_empty());
//! ```
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use opcs_core::{check_sequence, Chapter, Code, Laterality};

/// The README's example, compiled and run as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}

/// A source of synthetic episodes (spec/07 rule 4).
#[derive(Debug, Clone)]
pub struct Faker {
    state: u64,
}

impl Faker {
    /// A generator whose output is determined by `seed`.
    #[must_use]
    pub const fn with_seed(seed: u64) -> Self {
        Self { state: seed }
    }

    /// The next episode: codes in recorded order (spec/07 rules 2 and 3).
    pub fn episode(&mut self) -> Vec<Code> {
        let mut episode = Vec::new();
        self.group(&mut episode);
        if self.one_in(4) {
            self.group(&mut episode);
        }
        episode
    }

    fn group(&mut self, episode: &mut Vec<Code>) {
        let primary = self.push(episode, Self::primary_chapter);
        if self.one_in(2) {
            self.push(episode, |_| Chapter::Y);
        }
        if self.one_in(2) {
            self.push(episode, |_| Chapter::Z);
        }
        if primary.chapter() != Some(Chapter::K) && self.one_in(3) {
            let sides = [Laterality::Bilateral, Laterality::Right, Laterality::Left];
            if let Some(side) = self.pick(&sides) {
                episode.push(side.code());
            }
        }
    }

    /// Append a code from a chosen chapter that leaves the episode without
    /// findings, drawing again until one does.
    fn push(&mut self, episode: &mut Vec<Code>, chapter: impl Fn(&mut Self) -> Chapter) -> Code {
        loop {
            let chosen = chapter(self);
            let Some(code) = self.code_in(chosen) else {
                continue;
            };
            // Laterality is added separately (spec/07 rule 2).
            if code.category().as_str() == "Z94" {
                continue;
            }
            episode.push(code);
            if check_sequence(episode).is_empty() {
                return code;
            }
            episode.pop();
        }
    }

    /// One of Chapters A–X.
    fn primary_chapter(&mut self) -> Chapter {
        let primary: Vec<Chapter> = Chapter::ALL
            .into_iter()
            .filter(|c| !matches!(c, Chapter::Y | Chapter::Z))
            .collect();
        self.pick(&primary).unwrap_or(Chapter::A)
    }

    /// A code with a category in the chapter's published ranges.
    fn code_in(&mut self, chapter: Chapter) -> Option<Code> {
        let categories: Vec<(char, u8)> = chapter
            .published_ranges()?
            .iter()
            .flat_map(|r| (r.first..=r.last).map(move |n| (r.letter, n)))
            .collect();
        let (letter, number) = self.pick(&categories)?;
        let subdivision = self.pick(&[1_u8, 2, 3, 4, 5, 6, 7, 8, 9])?;
        Code::parse(&format!("{letter}{number:02}.{subdivision}")).ok()
    }

    fn one_in(&mut self, n: u64) -> bool {
        self.next_u64().checked_rem(n) == Some(0)
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> Option<T> {
        let len = u64::try_from(items.len()).ok()?;
        let index = usize::try_from(self.next_u64().checked_rem(len)?).ok()?;
        items.get(index).copied()
    }

    /// SplitMix64.
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}
