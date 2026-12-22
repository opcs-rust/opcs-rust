#![no_main]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;
use opcs_core::Classification;

fuzz_target!(|data: &[u8]| {
    if let Ok(release) = Classification::from_reader(data) {
        let mut rows = String::new();
        for (category, title) in release.categories() {
            rows.push_str(&format!("{category}\t{title}\n"));
        }
        for (code, title) in release.codes() {
            rows.push_str(&format!("{code}\t{title}\n"));
        }
        assert_eq!(
            Classification::from_reader(rows.as_bytes()).ok(),
            Some(release)
        );
    }
});
