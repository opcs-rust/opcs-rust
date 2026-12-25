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

use opcs_core::{Chapter, Code, Laterality, check_sequence, is_laterality_code};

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
            episode.extend(self.pick(sides.into_iter()).map(Laterality::code));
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
        let primary = Chapter::ALL.into_iter().filter(|c| !c.is_subsidiary());
        self.pick(primary).unwrap_or(Chapter::A)
    }

    /// A code with a category in the chapter's published ranges.
    fn code_in(&mut self, chapter: Chapter) -> Option<Code> {
        let categories = chapter
            .published_ranges()
            .iter()
            .flat_map(|r| (r.first..=r.last).map(move |n| (r.letter, n)));
        self.pick(categories).zip(self.pick(1_u8..=9)).and_then(
            |((letter, number), subdivision)| {
                Code::parse(&format!("{letter}{number:02}.{subdivision}")).ok()
            },
        )
    }

    fn one_in(&mut self, n: u64) -> bool {
        self.next_u64().checked_rem(n) == Some(0)
    }

    // Count and index the same small, repeatable range without allocating a
    // vector. Keep one random draw per choice to preserve seeded episodes.
    fn pick<T>(&mut self, mut items: impl Iterator<Item = T> + Clone) -> Option<T> {
        let index = u64::try_from(items.clone().count())
            .ok()
            .and_then(|len| self.next_u64().checked_rem(len))
            .and_then(|offset| usize::try_from(offset).ok())?;
        items.nth(index)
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
    fn empty_and_singleton_choices() {
        let mut faker = Faker::with_seed(42);
        assert_eq!(faker.pick(std::iter::empty::<u8>()), None);
        assert_eq!(faker.pick(7..=7), Some(7));
    }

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
