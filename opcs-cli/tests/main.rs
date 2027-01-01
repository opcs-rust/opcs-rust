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
    // PGCS10 biopsy and PGCS14 ordering (spec/03 rule 2).
    for args in [
        &["check", "H20.1", "Z28.2", "Y20.9", "Z28.4"][..],
        &["check", "A01.1", "Y01.1", "Z10.1"],
    ] {
        assert_eq!(opcs(args), (0, String::new(), String::new()));
    }
    let (code, out, _) = opcs(&["check", "A01.1", "Z10.1", "Y01.1"]);
    assert_eq!(code, 0);
    assert!(out.starts_with("warning: ") && out.ends_with("[PGCS14]\n"));
    // A harvest code follows the graft site (PGCS12).
    assert_eq!(
        opcs(&["check", "A63.1", "Z10.1", "Z94.2", "Y54.1", "Z94.2"]),
        (0, String::new(), String::new())
    );
    let (code, out, _) = opcs(&["check", "W38.0", "W37.2"]);
    assert_eq!(code, 1);
    assert!(out.contains("[PGCS16]"));
    // Warnings alone exit 0.
    let (code, out, _) = opcs(&["check", "M53.3"]);
    assert_eq!(code, 0);
    assert!(out.starts_with("warning: "));
    let (code, out, _) = opcs(&["check", "K40.1", "Z94.2", "Y76.1", "O57.1"]);
    assert_eq!(code, 1);
    let lines: Vec<_> = out.lines().collect();
    assert_eq!(lines.len(), 4);
    assert!(lines[0].ends_with("[PCSZ2]"));
    assert!(lines[1].ends_with("[PGCS14]"));
    assert!(lines[2].ends_with("[PRule6]"));
    assert!(lines[3].contains("NCCS OPCS-4 (2026) [PRule5]"));
    let (code, out, _) = opcs(&["check", "E07.8"]);
    assert_eq!(code, 1);
    assert_eq!(
        out,
        "error: E07.8 (position 1): only the principal category may use .8 or .9 [PRule5]\n"
    );
}

#[test]
fn chapters_rule_3() {
    let (code, out, _) = opcs(&["chapters"]);
    assert_eq!(code, 0);
    assert_eq!(out.lines().count(), 24);
    assert!(
        out.contains("Y\tSubsidiary Classification of Methods of Operation\tY01-Y99, O44, O48\n")
    );
    assert!(out.contains("F\tMouth\tF01-F67\n"));
    assert_eq!(opcs(&["chapters", "x"]).0, 2);
}

#[test]
fn standard_rule_4() {
    assert_eq!(
        opcs(&["standard", "PGCS14"]).1,
        "PGCS14\tSequencing of codes in Chapter Y with codes in Chapter Z\tpage 50\n"
    );
    assert_eq!(
        opcs(&["standard", "Appendix 1"]).1,
        "Appendix 1\tProcedures performed for pelvic organ prolapse and stress urinary incontinence\tpage 206\n"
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
    // --release may come after the codes or words, once.
    assert_eq!(
        opcs(&["title", "C47.9", "--release", p]).1,
        "C47.9\tUnspecified closure of cornea\n"
    );
    assert_eq!(opcs(&["search", "OTHER", "--release", p, "closure"]).1, out);
    let (code, _, err) = opcs(&["title", "--release", p, "C47.9", "--release", p]);
    assert_eq!((code, err.as_str()), (2, "opcs: --release is given once\n"));
    assert_eq!(opcs(&["title", "C47.9", "--release"]).0, 2);
    assert_eq!(opcs(&["search", "--release", p]).0, 2);
    assert_eq!(opcs(&["search", "--release", p, "  "]).0, 2);
    assert_eq!(opcs(&["title", "--file", p, "C47.8"]).0, 2);
    let (code, out, _) = opcs(&["title", "--release", p, "C47.8", "bad"]);
    assert_eq!(code, 2);
    assert!(out.is_empty());
    std::fs::write(&f, "A01\tsample\n A011 \ttitle\n").unwrap();
    let (code, out, err) = opcs(&["search", "--release", p, "title"]);
    assert_eq!(code, 2);
    assert!(out.is_empty());
    assert!(err.contains("line 2:"), "{err}");
    let ordered = "L99.9\tx\nO01.1\tx\nO56.1\tx\nM01.1\tx\nW38.1\tx\nW38.9\tx\nW38.0\tx\n";
    std::fs::write(&f, ordered.lines().rev().collect::<Vec<_>>().join("\n")).unwrap();
    assert_eq!(opcs(&["search", "--release", p, "x"]).1, ordered);
    assert_eq!(
        opcs(&["title", "--release", p, "W38.0", "M01.1"]).1,
        "W38.0\tx\nM01.1\tx\n"
    );
    std::fs::write(&f, "invalid row").unwrap();
    let (code, out, err) = opcs(&["title", "--release", p, "C47.8"]);
    assert_eq!(code, 2);
    assert!(out.is_empty());
    assert!(err.contains("line 1: no tab"));
    std::fs::remove_file(f).unwrap();
}

#[test]
fn validate_requests_before_opening_release_rule_6() {
    let missing = "/nonexistent/opcs.txt";
    for (args, message) in [
        (
            &["title", "--release", missing][..],
            "expected at least one code",
        ),
        (
            &["title", "A011", "--release", missing, "bad"],
            "bad: wrong length: 3 characters",
        ),
        (&["search", "--release", missing], "expected search words"),
        (
            &["search", " ", "\t", "--release", missing],
            "expected search words",
        ),
        (&["title", "bad"], "expected --release <FILE>"),
        (
            &["search", "--release", missing, "--release", missing],
            "--release is given once",
        ),
    ] {
        assert_eq!(
            opcs(args),
            (2, String::new(), format!("opcs: {message}\n")),
            "{args:?}"
        );
    }
}

#[cfg(unix)]
#[test]
fn invalid_argument_encoding_is_a_usage_error() {
    use std::os::unix::ffi::OsStrExt;
    let output = Command::new(env!("CARGO_BIN_EXE_opcs"))
        .arg("parse")
        .arg(std::ffi::OsStr::from_bytes(b"H22\xff"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert_eq!(output.stderr, b"opcs: arguments must be UTF-8\n");
}

#[test]
fn usage_rule_6() {
    let usage = opcs(&["--help"]);
    assert_eq!(usage.0, 0);
    assert!(usage.1.starts_with("usage: opcs"));
    assert_eq!(opcs(&[]), usage);
    for command in [
        "parse", "check", "chapters", "standard", "title", "search", "fake",
    ] {
        assert_eq!(opcs(&[command, "--help"]), usage, "{command}");
        assert_eq!(opcs(&[command, "-h"]), usage, "{command}");
    }
    assert_eq!(opcs(&["frobnicate", "--help"]).0, 2);
    let version = format!("opcs {}\n", env!("CARGO_PKG_VERSION"));
    assert_eq!(opcs(&["--version"]), (0, version.clone(), String::new()));
    assert_eq!(opcs(&["-V"]).1, version);
    assert_eq!(opcs(&["frobnicate"]).0, 2);
    assert_eq!(
        opcs(&["title", "--release", "/nonexistent/opcs.txt", "C47.9"]).0,
        2
    );
    assert_eq!(opcs(&["title", "C47.9"]).0, 2);
    assert_eq!(opcs(&["check"]).0, 2);
}

/// A file size limit of zero makes every write fail, as a full disk would.
#[cfg(unix)]
#[test]
fn lost_output_is_a_failure_rule_6() {
    let path = std::env::temp_dir().join(format!("opcs-cli-lost-{}.txt", std::process::id()));
    let output = Command::new("sh")
        .args([
            "-c",
            "trap '' XFSZ; ulimit -f 0; { \"$0\" chapters 2>&1 >\"$1\"; echo \"exit $?\"; } | cat",
        ])
        .arg(env!("CARGO_BIN_EXE_opcs"))
        .arg(&path)
        .output()
        .unwrap();
    std::fs::remove_file(path).unwrap();
    let message = String::from_utf8(output.stdout).unwrap();
    assert!(
        message.starts_with("opcs: cannot write output: ") && message.ends_with("\nexit 2\n"),
        "{message:?}"
    );
}

#[test]
fn fake_rule_7() {
    let (code, one, err) = opcs(&["fake"]);
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(one.lines().count(), 1);
    assert_eq!(opcs(&["fake", "--seed", "0"]).1, "B01.2 Y15.4\n");
    assert_eq!(
        opcs(&["fake", "--seed", "42"]).1,
        "K10.1 Y43.7 X13.9 Y71.2 Z09.6 Z94.1\n"
    );
    // Without a seed, every run differs: 25 episodes never match by chance.
    let unseeded = ["fake", "--count", "25"];
    assert_ne!(opcs(&unseeded).1, opcs(&unseeded).1);
    // Seed 0 is a seed like any other, not the absence of one.
    let zero = ["fake", "--seed", "0", "--count", "25"];
    assert_eq!(opcs(&zero).1, opcs(&zero).1);

    let (code, many, _) = opcs(&["fake", "--count", "25", "--seed", "42"]);
    assert_eq!(code, 0);
    assert_eq!(many.lines().count(), 25);
    assert_eq!(opcs(&["fake", "--seed", "42", "--count", "25"]).1, many);
    for line in many.lines() {
        let mut args = vec!["check"];
        args.extend(line.split(' '));
        assert_eq!(opcs(&args), (0, String::new(), String::new()), "{line}");
    }

    for bad in [
        &["fake", "--count", "0"][..],
        &["fake", "--count", "10001"],
        &["fake", "--count"],
        &["fake", "--count", "1", "--count", "2"],
        &["fake", "--seed", "-1"],
        &["fake", "--seed", "1", "--seed", "2"],
        &["fake", "extra"],
    ] {
        let (code, out, err) = opcs(bad);
        assert_eq!((code, out.as_str()), (2, ""), "{bad:?}");
        assert!(err.starts_with("opcs: "), "{bad:?}");
    }
}
