//! Runs the real `opcs` binary, per spec/06-cli.md.
#![forbid(unsafe_code)]
#![expect(
    clippy::unwrap_used,
    reason = "tests fail loudly on a broken environment"
)]

use std::process::Command;

fn opcs(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_opcs"))
        .args(args)
        .output()
        .unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

fn release_file() -> std::path::PathBuf {
    // Hand-written rows (spec/05 rule 4), not a release extract.
    let path = std::env::temp_dir().join(format!("opcs-cli-test-{}.txt", std::process::id()));
    std::fs::write(&path, "C47\tClosure of cornea\nC47.8\tOther specified closure of cornea\nC47.9\tUnspecified closure of cornea\n").unwrap();
    path
}

#[test]
fn parse_rule_1() {
    let (code, out, _) = opcs(&["parse", "H229", "O29.1", "C47.8"]);
    assert_eq!(code, 0);
    assert_eq!(
        out,
        "H22.9\tH22\tH Lower Digestive Tract\tunspecified\n\
         O29.1\tO29\tW Other Bones and Joints\n\
         C47.8\tC47\tC Eye\tother specified\n"
    );
    assert!(opcs(&["parse", "O99.1"]).1.contains("unknown chapter"));
    let (code, _, err) = opcs(&["parse", "I22.9"]);
    assert_eq!(code, 2);
    assert!(err.starts_with("opcs: I22.9: "));
}

#[test]
fn check_rule_2() {
    assert_eq!(
        opcs(&["check", "O29.1", "Y76.7", "W84.4", "Z81.2", "Z94.2"]),
        (0, String::new(), String::new())
    );
    let (code, out, _) = opcs(&["check", "Z94.2", "M10.4"]);
    assert_eq!(code, 1);
    assert!(out.contains("[PRule7]"));
    // Warnings alone exit 0.
    let (code, out, _) = opcs(&["check", "M53.3"]);
    assert_eq!(code, 0);
    assert!(out.starts_with("warning: "));
}

#[test]
fn chapters_rule_3() {
    let (code, out, _) = opcs(&["chapters"]);
    assert_eq!(code, 0);
    assert_eq!(out.lines().count(), 24);
    assert!(
        out.contains("Y\tSubsidiary Classification of Methods of Operation\tY01-Y99, O44, O48\n")
    );
    assert!(out.contains("F\tMouth\t(not listed in NCCS 2025)\n"));
    assert_eq!(opcs(&["chapters", "x"]).0, 2);
}

#[test]
fn standard_rule_4() {
    assert_eq!(
        opcs(&["standard", "PGCS14"]).1,
        "PGCS14\tSequencing of codes in Chapter Y with codes in Chapter Z\tpage 47\n"
    );
    assert_eq!(opcs(&["standard", "Nope"]).0, 2);
    assert_eq!(opcs(&["standard"]).0, 2);
}

#[test]
fn release_rule_5() {
    let f = release_file();
    let p = f.to_str().unwrap();
    let (code, out, _) = opcs(&["title", "--release", p, "C47.9"]);
    assert_eq!(
        (code, out.as_str()),
        (0, "C47.9\tUnspecified closure of cornea\n")
    );
    let (code, out, _) = opcs(&["title", "--release", p, "C47.1"]);
    assert_eq!((code, out.as_str()), (1, "C47.1\t(not in release)\n"));
    let (code, out, _) = opcs(&["search", "--release", p, "OTHER", "closure"]);
    assert_eq!(
        (code, out.as_str()),
        (0, "C47.8\tOther specified closure of cornea\n")
    );
    assert_eq!(opcs(&["search", "--release", p]).0, 2);
    std::fs::remove_file(f).unwrap();
}

#[test]
fn usage_rule_6() {
    assert_eq!(opcs(&[]).0, 0);
    assert!(opcs(&["--help"]).1.starts_with("usage: opcs"));
    assert_eq!(opcs(&["frobnicate"]).0, 2);
    assert_eq!(
        opcs(&["title", "--release", "/nonexistent/opcs.txt", "C47.9"]).0,
        2
    );
    assert_eq!(opcs(&["title", "C47.9"]).0, 2);
    assert_eq!(opcs(&["check"]).0, 2);
}
