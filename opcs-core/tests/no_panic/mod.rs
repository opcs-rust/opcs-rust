//! No public parser panics on any input its types allow (CLAUDE.md rule 6):
//! every string of length 0-5 over a charset mixing valid and hostile
//! characters, through every parser and the sequence checker.

use opcs_core::{check_sequence, Category, Code};

const CHARSET: [char; 12] = ['A', 'I', 'O', 'Z', 'h', '0', '9', '.', '-', ' ', 'É', '普'];

fn strings_up_to(len: usize) -> Vec<String> {
    let mut all = vec![String::new()];
    let mut layer = vec![String::new()];
    for _ in 0..len {
        layer = layer
            .iter()
            .flat_map(|s| CHARSET.iter().map(move |c| format!("{s}{c}")))
            .collect();
        all.extend(layer.iter().cloned());
    }
    all
}

#[test]
fn parsers_never_panic_and_round_trip() {
    let inputs = strings_up_to(5);
    assert_eq!(inputs.len(), 271_453); // 1 + 12 + 144 + 1728 + 20736 + 248832
    let mut codes = Vec::new();
    for s in &inputs {
        if let Ok(c) = Code::parse(s) {
            // Display is canonical and re-parses to the same code.
            assert_eq!(Code::parse(c.as_str()), Ok(c), "{s:?}");
            let _ = (c.chapter(), c.is_subsidiary(), c.subdivision());
            codes.push(c);
        }
        if let Ok(c) = Category::parse(s) {
            assert_eq!(Category::parse(c.as_str()), Ok(c), "{s:?}");
            let _ = (c.chapter(), c.number());
        }
    }
    assert!(!codes.is_empty());
    let _ = check_sequence(&codes);
}
