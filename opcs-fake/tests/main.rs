//! spec/07-fake.md.
#![forbid(unsafe_code)]

use std::collections::BTreeSet;

use opcs_core::{check_sequence, is_laterality_code, Chapter, Code};
use opcs_fake::Faker;

fn episodes(seed: u64, count: usize) -> Vec<Vec<Code>> {
    let mut faker = Faker::with_seed(seed);
    std::iter::repeat_with(|| faker.episode())
        .take(count)
        .collect()
}

#[test]
fn same_seed_same_episodes_rule_4() {
    assert_eq!(episodes(7, 50), episodes(7, 50));
    assert_ne!(episodes(7, 50), episodes(8, 50));
    assert_ne!(episodes(u64::MAX, 2), episodes(0, 2));
}

#[test]
fn episodes_have_the_specified_shape_rules_2_and_3() {
    let mut chapters = BTreeSet::new();
    let mut lateralities = 0_usize;
    for episode in episodes(1, 20_000) {
        assert!(check_sequence(&episode).is_empty(), "{episode:?}");
        let mut primary = None;
        let mut groups = 0_usize;
        for code in episode {
            assert!((1..=9).contains(&code.subdivision()));
            let chapter = code.chapter();
            chapters.extend(chapter);
            if !code.is_subsidiary() {
                primary = chapter;
                groups = groups.saturating_add(1);
            }
            assert!(primary.is_some(), "subsidiary code first");
            if is_laterality_code(code) {
                lateralities = lateralities.saturating_add(1);
                assert_ne!(primary, Some(Chapter::K));
            }
        }
        assert!((1..=2).contains(&groups));
    }
    assert_eq!(chapters.len(), Chapter::ALL.len());
    assert!(lateralities > 0);
}
