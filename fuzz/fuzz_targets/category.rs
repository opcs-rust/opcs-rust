#![no_main]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;
use opcs_core::Category;

fuzz_target!(|s: &str| {
    if let Ok(category) = Category::parse(s) {
        assert_eq!(category.as_str(), s);
        assert_eq!(format!("{}{:02}", category.letter(), category.number()), s);
        if let Some(principal) = category.principal() {
            assert_eq!(principal.chapter(), category.chapter());
            assert_eq!(principal.principal(), None);
        }
    }
});
