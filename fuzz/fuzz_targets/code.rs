#![no_main]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;
use opcs_core::Code;

fuzz_target!(|s: &str| {
    if let Ok(code) = Code::parse(s) {
        assert_eq!(Code::parse(code.as_str()), Ok(code));
        assert_eq!(Code::parse(&code.as_str().replace('.', "")), Ok(code));
        assert_eq!(code.category().chapter(), code.chapter());
        assert_eq!(
            code.subdivision().to_string(),
            code.as_str().get(4..).unwrap_or("")
        );
    }
});
