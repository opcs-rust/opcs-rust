//! The facade re-exports the family (spec/08). Run with `--all-features`.
#![forbid(unsafe_code)]

#[test]
fn root_is_core_rule_2() {
    let code: opcs_core::Code = "H22.9".parse::<opcs::Code>().unwrap();
    assert_eq!(code.to_string(), "H22.9");
}

#[cfg(feature = "fake")]
#[test]
fn fake_feature_rule_3() {
    let episode = opcs::fake::Faker::with_seed(1).episode();
    assert!(opcs::check_sequence(&episode).is_empty());
}

#[cfg(feature = "cli")]
#[test]
fn cli_feature_rule_3() {
    let _run: fn() -> std::process::ExitCode = opcs::cli::run;
}
