//! Compare the lookup tables to the normative spec/02 data in the checkout.
use opcs_core::status::{PAUSED_CODES, RETIRED_CATEGORIES, RETIRED_CODES};
use opcs_core::{check_sequence, Category, Chapter, Code, Rule};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

#[test]
fn principal_pairs_match_the_spec() {
    let spec = fs::read_to_string(root().join("spec/02-chapters.md")).unwrap();
    let mut pairs = BTreeMap::new();
    for word in spec.split_whitespace() {
        let Some((principal, extended)) = word.trim_end_matches(',').split_once('→') else {
            continue;
        };
        let principal = Category::parse(principal).unwrap();
        let extended = Category::parse(extended).unwrap();
        assert_eq!(principal.chapter(), extended.chapter());
        assert_eq!(principal.principal(), None);
        assert!(pairs.insert(extended, principal).is_none());
    }
    assert_eq!(pairs.len(), 131);
    for letter in ('A'..='Z').filter(|&c| c != 'I') {
        for n in 0..=99 {
            let category = Category::parse(&format!("{letter}{n:02}")).unwrap();
            let expected = pairs.get(&category).copied();
            assert_eq!(category.principal(), expected, "{category}");
            for digit in [7, 8, 9] {
                let code = Code::parse(&format!("{category}.{digit}")).unwrap();
                let findings = check_sequence(&[code]);
                assert_eq!(
                    findings
                        .iter()
                        .any(|f| f.rule == Rule::ExtendedCategoryResidual),
                    expected.is_some() && digit >= 8,
                    "{code}"
                );
            }
        }
    }
}

#[test]
fn chapter_ranges_agree_across_spec_library_and_site() {
    let spec = fs::read_to_string(root().join("spec/02-chapters.md")).unwrap();
    let site = root().join("opcs-rust.github.io");
    let table = fs::read_to_string(site.join("src/lib/chapters.ts")).unwrap();
    let mut topics = Vec::new();
    for locale in fs::read_dir(site.join("locales")).unwrap() {
        let locale = locale.unwrap().path();
        if !locale.is_dir() {
            continue;
        }
        for topic in fs::read_dir(locale.join("topics")).unwrap() {
            let path = topic.unwrap().path();
            if fs::read_to_string(path.join(".locale-peer-id"))
                .unwrap()
                .trim()
                == "90cf02e3371baa330281d36acffea9db"
            {
                topics.push((
                    path.clone(),
                    fs::read_to_string(path.join("index.md")).unwrap(),
                ));
            }
        }
    }
    assert_eq!(topics.len(), 11);
    for chapter in Chapter::ALL {
        let letter = chapter.letter();
        let title = chapter.title();
        let ranges = chapter
            .published_ranges()
            .unwrap()
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ")
            .replace('-', "–");
        assert!(
            spec.contains(&format!("| {letter} | {title} | {ranges} |")),
            "{letter}"
        );
        assert!(
            table.contains(&format!(
                "letter: '{letter}', title: '{title}', ranges: '{ranges}'"
            )),
            "{letter}"
        );
        for (path, body) in &topics {
            assert!(
                body.lines()
                    .any(|line| line.starts_with(&format!("| `{letter}` |"))
                        && line.ends_with(&format!("| {ranges} |"))),
                "{} {letter}",
                path.display()
            );
        }
    }
}

#[test]
fn status_lists_match_the_spec() {
    let spec = fs::read_to_string(root().join("spec/03-sequencing.md")).unwrap();

    let (_, from_rule3) = spec.split_once("3. **Retired codes**").unwrap();
    let (rule3, from_rule4) = from_rule3.split_once("4. **Paused procedures**").unwrap();
    let (_, retired_body) = rule3.split_once("— error.").unwrap();
    let (codes_part, categories_part) = retired_body
        .split_once("and every code in categories")
        .unwrap();

    let retired_codes: Vec<String> = codes_part
        .split_whitespace()
        .map(|token| {
            Code::parse(token.trim_end_matches(','))
                .unwrap()
                .to_string()
        })
        .collect();
    assert_eq!(retired_codes, RETIRED_CODES);

    let retired_categories: Vec<String> = categories_part
        .split_whitespace()
        .map(|token| {
            Category::parse(token.trim_end_matches([',', '.']))
                .unwrap()
                .to_string()
        })
        .collect();
    assert_eq!(retired_categories, RETIRED_CATEGORIES);

    let (rule4, _) = from_rule4.split_once("5. **No laterality").unwrap();
    let (_, paused_body) = rule4.split_once("— warning.").unwrap();
    let (paused_part, _) = paused_body.split_once(':').unwrap();
    let paused_codes: Vec<String> = paused_part
        .split_whitespace()
        .map(|token| {
            Code::parse(token.trim_end_matches(','))
                .unwrap()
                .to_string()
        })
        .collect();
    assert_eq!(paused_codes, PAUSED_CODES);
}
