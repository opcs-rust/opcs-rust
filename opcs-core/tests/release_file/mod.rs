//! Local format check for a maintainer's Codes and Titles file (spec/05 rule 6).
use opcs_core::{Classification, LoadError};
use std::io::{self, Read};

fn summary(input: impl Read) -> Result<String, String> {
    // Keep a bounded copy to distinguish spellings after the loader normalizes them.
    // Include one byte past the limit so the loader can reject an oversized file.
    let mut bytes = Vec::new();
    input
        .take(16_777_217)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    let release = Classification::from_reader(bytes.as_slice()).map_err(|error| match error {
        LoadError::BadCode { line, .. } => format!("line {line}: invalid key"),
        LoadError::Duplicate { line, .. } => format!("line {line}: duplicate key"),
        other => other.to_string(),
    })?;
    let headings = release.categories().count();
    let dotted = bytes
        .split(|&b| b == b'\n')
        .filter_map(|row| row.split(|&b| b == b'\t').next())
        .filter(|key| key.contains(&b'.'))
        .count();
    let undotted = release.len().checked_sub(dotted).unwrap();
    let missing = release
        .codes()
        .filter(|(code, _)| release.category_title(code.category()).is_none())
        .count();
    let counts = format!(
        "headings={headings} dotted={dotted} undotted={undotted} codes_without_heading={missing}"
    );
    if headings == 0 || release.is_empty() {
        return Err(format!("need both headings and codes: {counts}"));
    }
    Ok(counts)
}

#[test]
#[ignore = "requires a local Codes and Titles TXT file on stdin"]
fn check_trud() -> Result<(), String> {
    println!("{}", summary(io::stdin().lock())?);
    Ok(())
}

#[test]
fn counts_only_keys_rule_6() {
    let rows = "\u{feff}A01\tExample.\r\nA011\tOne.\tmore.\r\n\nB02.2\tTwo\n";
    assert_eq!(
        summary(rows.as_bytes()).unwrap(),
        "headings=1 dotted=1 undotted=1 codes_without_heading=1"
    );
    for partial in ["", "A01\tExample", "A011\tOne"] {
        assert!(summary(partial.as_bytes()).is_err());
    }
}

#[test]
fn diagnostics_omit_release_content_rule_6() {
    for (input, expected) in [
        ("A011\tOne\nA01.1\tTwo", "line 2: duplicate key"),
        (" A01\tOne", "line 1: invalid key"),
        ("A01\tOne\nTwo", "line 2: no tab between code and title"),
    ] {
        assert_eq!(summary(input.as_bytes()).unwrap_err(), expected);
    }
}
