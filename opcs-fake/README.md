# opcs-fake

Synthetic OPCS-4 coded episodes for tests and demonstrations
(spec/07-fake.md).

Codes are structurally plausible but **may not exist** in any OPCS-4 release,
and an episode carries no clinical meaning. Every episode passes the
`opcs-core` sequencing checks. The same seed gives the same episodes.

```rust
use opcs_fake::Faker;

let episode = Faker::with_seed(7).episode();
assert!(opcs_core::check_sequence(&episode).is_empty());
assert_eq!(episode, Faker::with_seed(7).episode());
```

From the command line:

```sh
opcs fake --count 3             # new episodes each run
opcs fake --count 3 --seed 42   # the same episodes every time
```

This is an independent work, not affiliated with or endorsed by NHS England,
and ships no OPCS-4 classification content.
