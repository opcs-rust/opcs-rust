//! The `opcs` command-line tool, per spec/06-cli.md.
//!
//! The binary calls [`run`]; so can a program that depends on `opcs` with its
//! `cli` feature (spec/08 rule 4).
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fs::File;
use std::io::{BufReader, Write};
use std::process::ExitCode;

use opcs_core::standards::standard;
use opcs_core::{check_sequence, Chapter, Classification, Code, Severity};
use opcs_fake::Faker;

const USAGE: &str = "usage: opcs <command> [args...]

commands:
  parse <CODE>...                       canonical form, category, chapter
  check <CODE>...                       sequencing checks (exit 1 on errors)
  chapters                              the 24 chapters and their ranges
  standard <ID>                         an NCCS standard's title and page
  title --release <FILE> <CODE>...      code titles from a release file
  search --release <FILE> <WORDS>...    search titles in a release file
  fake [--count <N>] [--seed <N>]       synthetic episodes, one per line
";

/// A failure that exits 2 (spec/06 rule 6).
struct Fatal(String);

type Outcome = Result<bool, Fatal>;

fn parse_codes(args: &[String]) -> Result<Vec<Code>, Fatal> {
    if args.is_empty() {
        return Err(Fatal("expected at least one code".into()));
    }
    args.iter()
        .map(|a| Code::parse(a).map_err(|e| Fatal(format!("{a}: {e}"))))
        .collect()
}

fn chapter_text(chapter: Option<Chapter>) -> String {
    chapter.map_or_else(
        || "unknown chapter".to_owned(),
        |c| format!("{} {}", c.letter(), c.title()),
    )
}

/// spec/06 rule 1.
fn cmd_parse(out: &mut String, args: &[String]) -> Outcome {
    for code in parse_codes(args)? {
        let mut line = format!(
            "{code}\t{}\t{}",
            code.category(),
            chapter_text(code.chapter())
        );
        if code.is_other_specified() {
            line.push_str("\tother specified");
        } else if code.is_unspecified() {
            line.push_str("\tunspecified");
        }
        out.push_str(&line);
        out.push('\n');
    }
    Ok(true)
}

/// spec/06 rule 2.
fn cmd_check(out: &mut String, args: &[String]) -> Outcome {
    let findings = check_sequence(&parse_codes(args)?);
    for f in &findings {
        out.push_str(&f.to_string());
        out.push('\n');
    }
    Ok(!findings.iter().any(|f| f.severity() == Severity::Error))
}

/// spec/06 rule 3.
fn cmd_chapters(out: &mut String, args: &[String]) -> Outcome {
    if !args.is_empty() {
        return Err(Fatal("chapters takes no arguments".into()));
    }
    for c in Chapter::ALL {
        let ranges = c
            .published_ranges()
            .unwrap_or(&[])
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        out.push_str(&format!("{}\t{}\t{ranges}\n", c.letter(), c.title()));
    }
    Ok(true)
}

/// spec/06 rule 4.
fn cmd_standard(out: &mut String, args: &[String]) -> Outcome {
    let [id] = args else {
        return Err(Fatal("standard takes exactly one id".into()));
    };
    let s = standard(id).ok_or_else(|| Fatal(format!("{id}: no such standard")))?;
    out.push_str(&format!("{}\t{}\tpage {}\n", s.id, s.title, s.page));
    Ok(true)
}

fn load_release(args: &[String]) -> Result<(Classification, &[String]), Fatal> {
    let [flag, path, rest @ ..] = args else {
        return Err(Fatal("expected --release <FILE>".into()));
    };
    if flag != "--release" {
        return Err(Fatal("expected --release <FILE>".into()));
    }
    let file = File::open(path).map_err(|e| Fatal(format!("{path}: {e}")))?;
    let c = Classification::from_reader(BufReader::new(file))
        .map_err(|e| Fatal(format!("{path}: {e}")))?;
    Ok((c, rest))
}

/// spec/06 rule 5.
fn cmd_title(out: &mut String, args: &[String]) -> Outcome {
    let (release, rest) = load_release(args)?;
    let mut all_found = true;
    for code in parse_codes(rest)? {
        match release.title(code) {
            Some(t) => out.push_str(&format!("{code}\t{t}\n")),
            None => {
                all_found = false;
                out.push_str(&format!("{code}\t(not in release)\n"));
            }
        }
    }
    Ok(all_found)
}

/// spec/06 rule 5.
fn cmd_search(out: &mut String, args: &[String]) -> Outcome {
    let (release, rest) = load_release(args)?;
    if rest.iter().all(|word| word.trim().is_empty()) {
        return Err(Fatal("expected search words".into()));
    }
    for (code, t) in release.search(&rest.join(" ")) {
        out.push_str(&format!("{code}\t{t}\n"));
    }
    Ok(true)
}

/// spec/06 rule 7.
fn cmd_fake(out: &mut String, args: &[String]) -> Outcome {
    let mut count: Option<u16> = None;
    let mut seed: Option<u64> = None;
    let mut rest = args.iter();
    while let Some(flag) = rest.next() {
        let value = rest.next();
        match flag.as_str() {
            "--count" if count.is_none() => {
                count = value
                    .and_then(|v| v.parse().ok())
                    .filter(|n| (1..=10_000).contains(n));
                if count.is_none() {
                    return Err(Fatal("--count takes a number from 1 to 10000".into()));
                }
            }
            "--seed" if seed.is_none() => {
                seed = value.and_then(|v| v.parse().ok());
                if seed.is_none() {
                    return Err(Fatal("--seed takes a whole number".into()));
                }
            }
            _ => {
                return Err(Fatal(
                    "fake takes --count <N> and --seed <N>, once each".into(),
                ))
            }
        }
    }
    let mut faker = Faker::with_seed(seed.unwrap_or(0));
    for _ in 0..count.unwrap_or(1) {
        let codes: Vec<String> = faker.episode().iter().map(ToString::to_string).collect();
        out.push_str(&codes.join(" "));
        out.push('\n');
    }
    Ok(true)
}

fn dispatch(args: &[String], out: &mut String) -> Outcome {
    let Some((cmd, rest)) = args.split_first() else {
        out.push_str(USAGE);
        return Ok(true);
    };
    match cmd.as_str() {
        "-h" | "--help" | "help" => {
            out.push_str(USAGE);
            Ok(true)
        }
        "parse" => cmd_parse(out, rest),
        "check" => cmd_check(out, rest),
        "chapters" => cmd_chapters(out, rest),
        "standard" => cmd_standard(out, rest),
        "title" => cmd_title(out, rest),
        "search" => cmd_search(out, rest),
        "fake" => cmd_fake(out, rest),
        other => Err(Fatal(format!("unknown command {other:?}\n{USAGE}"))),
    }
}

/// Run the command line on this process's arguments, writing to its standard
/// output and error, and return the exit status (spec/06 rule 6).
pub fn run() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| {
            arg.into_string()
                .map_err(|_| Fatal("arguments must be UTF-8".into()))
        })
        .collect::<Result<Vec<_>, _>>();
    let mut out = String::new();
    let result = args.and_then(|args| dispatch(&args, &mut out));
    // A closed stdout (e.g. piped into `head`) is not worth a panic.
    let _ignored = std::io::stdout().write_all(out.as_bytes());
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(Fatal(msg)) => {
            let _ignored = writeln!(std::io::stderr(), "opcs: {msg}");
            ExitCode::from(2)
        }
    }
}
