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

use opcs_core::{check_sequence, is_laterality_code, Chapter, Code, Laterality};

/// The README's example, compiled and run as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}

/// Draws before giving up on a code (spec/07 rule 2). Few draws are rejected,
/// so this is only reached if a check leaves nothing to draw.
const MAX_DRAWS: usize = 1000;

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
        let primary = self.push_first(episode, Self::primary_chapter);
        if self.one_in(2) {
            self.push(episode, |_| Chapter::Y);
        }
        if self.one_in(2) {
            self.push(episode, |_| Chapter::Z);
        }
        if primary.and_then(|code| code.chapter()) != Some(Chapter::K) && self.one_in(3) {
            let sides = [Laterality::Bilateral, Laterality::Right, Laterality::Left];
            if let Some(side) = self.pick(&sides) {
                episode.push(side.code());
            }
        }
    }

    /// As `push`, with A01.1 when drawing fails, so an episode is never empty.
    fn push_first(
        &mut self,
        episode: &mut Vec<Code>,
        chapter: impl Fn(&mut Self) -> Chapter,
    ) -> Option<Code> {
        self.push(episode, chapter).or_else(|| {
            let known = Code::parse("A01.1").ok();
            episode.extend(known);
            known
        })
    }

    /// Append a code from a chosen chapter that leaves the episode without
    /// findings, drawing until one does or `MAX_DRAWS` have failed.
    fn push(
        &mut self,
        episode: &mut Vec<Code>,
        chapter: impl Fn(&mut Self) -> Chapter,
    ) -> Option<Code> {
        (0..MAX_DRAWS).find_map(|_| {
            let chosen = chapter(self);
            // Laterality is added separately (spec/07 rule 2).
            let code = self
                .code_in(chosen)
                .filter(|code| !is_laterality_code(*code))?;
            episode.push(code);
            if check_sequence(episode).is_empty() {
                return Some(code);
            }
            episode.pop();
            None
        })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawing_gives_up_when_nothing_can_pass_rule_2() {
        // A Chapter Z code can never come first (spec/03 rule 1).
        let mut episode = Vec::new();
        let drawn = Faker::with_seed(1).push(&mut episode, |_| Chapter::Z);
        assert_eq!(drawn, None);
        assert!(episode.is_empty());

        let first = Faker::with_seed(1).push_first(&mut episode, |_| Chapter::Z);
        assert_eq!(first.map(|code| code.to_string()).as_deref(), Some("A01.1"));
        assert_eq!(first.as_slice(), episode);
    }
}
