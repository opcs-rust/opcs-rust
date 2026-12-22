//! Every `spec/NN rule M` citation in the crate and the spec resolves to a
//! numbered rule in that spec file (spec/README.md: rules are cited as
//! `spec/NN rule M`). Inserting or renumbering a rule means updating its
//! citations in the same change; this test says which ones you missed.

use std::fs;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Files that may carry citations: crate sources, tests, READMEs, skills,
/// site sources, and spec/.
fn cited_files(root: &Path) -> Vec<PathBuf> {
    let mut out = vec![
        root.join("CLAUDE.md"),
        root.join("README.md"),
        root.join("tasks.md"),
        root.join("opcs/README.md"),
        root.join("opcs-core/README.md"),
        root.join("opcs-cli/README.md"),
        root.join("opcs-fake/README.md"),
    ];
    let mut stack = vec![
        root.join("opcs/src"),
        root.join("opcs/tests"),
        root.join("opcs-core/src"),
        root.join("opcs-core/tests"),
        root.join("opcs-cli/src"),
        root.join("opcs-cli/tests"),
        root.join("opcs-fake/src"),
        root.join("opcs-fake/tests"),
        root.join("opcs-rust.github.io/src"),
        root.join("skills"),
        root.join("spec"),
    ];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else if path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| matches!(e, "rs" | "md" | "ts" | "svelte"))
            {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

/// The spec file for a two-digit number, e.g. "03" -> spec/03-sequencing.md.
fn spec_file(root: &Path, nn: &str) -> Option<PathBuf> {
    let prefix = format!("{nn}-");
    fs::read_dir(root.join("spec"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(&prefix) && n.ends_with(".md"))
        })
}

/// Top-level numbered rules in a spec file: lines of the form "M. ...".
fn rule_numbers(spec: &str) -> Vec<u32> {
    spec.lines()
        .filter_map(|l| l.split_once(". ").and_then(|(n, _)| n.parse().ok()))
        .collect()
}

fn leading_number(s: &str) -> Option<(u32, &str)> {
    let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    let n = s.get(..end)?.parse().ok()?;
    Some((n, s.get(end..)?))
}

/// Parse citations: "spec/NN rule M", "spec/NN rules A-B", "spec/NN-name.md rule M".
fn citations(text: &str) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    for (i, _) in text.match_indices("spec/") {
        let rest = text.get(i..).unwrap().strip_prefix("spec/").unwrap();
        let Some(nn) = rest
            .get(..2)
            .filter(|s| s.chars().all(|c| c.is_ascii_digit()))
        else {
            continue;
        };
        let mut after = rest.get(2..).unwrap();
        if after.starts_with('-') {
            let Some(end) = after.find(".md") else {
                continue;
            };
            after = after.get(end..).unwrap().strip_prefix(".md").unwrap();
        }
        let Some(tail) = after
            .strip_prefix(" rules ")
            .or_else(|| after.strip_prefix(" rule "))
        else {
            continue;
        };
        let Some((first, tail)) = leading_number(tail) else {
            continue;
        };
        let last = tail
            .strip_prefix('-')
            .and_then(leading_number)
            .map_or(first, |(n, _)| n);
        for n in first..=last {
            out.push((nn.to_owned(), n));
        }
    }
    out
}

#[test]
fn parser_reads_every_citation_form() {
    assert_eq!(citations("per spec/03 rule 2."), [("03".to_owned(), 2)]);
    assert_eq!(
        citations("spec/01 rules 1-3"),
        [("01".into(), 1), ("01".into(), 2), ("01".into(), 3)]
    );
    assert_eq!(
        citations("spec/03-sequencing.md rule 5"),
        [("03".to_owned(), 5)]
    );
    assert!(citations("see spec/README.md and spec/03-sequencing.md").is_empty());
}

#[test]
fn every_citation_resolves() {
    let root = repo_root();
    let mut checked = 0_usize;
    let mut broken = Vec::new();
    for file in cited_files(&root) {
        let text = fs::read_to_string(&file).unwrap();
        for (nn, rule) in citations(&text) {
            checked = checked.checked_add(1).unwrap();
            let ok = spec_file(&root, &nn)
                .map(|p| rule_numbers(&fs::read_to_string(p).unwrap()).contains(&rule))
                .unwrap_or(false);
            if !ok {
                broken.push(format!("{}: spec/{nn} rule {rule}", file.display()));
            }
        }
    }
    assert!(
        checked >= 20,
        "found only {checked} citations; is the parser broken?"
    );
    assert!(
        broken.is_empty(),
        "unresolved citations:\n{}",
        broken.join("\n")
    );
}
