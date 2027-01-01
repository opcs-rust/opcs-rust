//! The `opcs` command-line tool, per spec/06-cli.md.
//!
//! The binary calls [`run`]; so can a program that depends on `opcs` with its
//! `cli` feature (spec/08 rule 4).
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fs::File;
use std::hash::{BuildHasher, RandomState};
use std::io::{BufReader, ErrorKind, Write};
use std::ops::ControlFlow;
use std::process::ExitCode;

use opcs_core::standards::standard;
use opcs_core::{Chapter, Classification, Code, Severity, check_sequence};
use opcs_fake::Faker;

const VERSION: &str = concat!("opcs ", env!("CARGO_PKG_VERSION"), "\n");

const USAGE: &str = "usage: opcs <command> [args...]

commands:
  parse <CODE>...                       canonical form, category, chapter
  check <CODE>...                       sequencing checks (exit 1 on errors)
  chapters                              the 24 chapters and their ranges
  standard <ID>                         an NCCS standard's title and page
  title --release <FILE> <CODE>...      code titles from a release file
  search --release <FILE> <WORDS>...    search titles in a release file
  fake [--count <N>] [--seed <N>]       synthetic episodes, one per line
                                        (--seed gives the same ones again)

  --help, help                          this text; --help also after a command
  --version                             the version
";

/// A failure that exits 2 (spec/06 rule 6).
struct Fatal(String);

type Outcome = Result<bool, Fatal>;

fn parse_codes(args: &[impl AsRef<str>]) -> Result<Vec<Code>, Fatal> {
    if args.is_empty() {
        return Err(Fatal("expected at least one code".into()));
    }
    args.iter()
        .map(AsRef::as_ref)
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
fn cmd_parse(out: &mut dyn Write, args: &[String]) -> Outcome {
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
        line.push('\n');
        if emit(out, &line)?.is_break() {
            break;
        }
    }
    Ok(true)
}

/// spec/06 rule 2.
fn cmd_check(out: &mut dyn Write, args: &[String]) -> Outcome {
    let findings = check_sequence(&parse_codes(args)?);
    for f in &findings {
        if emit(out, &format!("{f}\n"))?.is_break() {
            break;
        }
    }
    Ok(!findings.iter().any(|f| f.severity() == Severity::Error))
}

/// spec/06 rule 3.
fn cmd_chapters(out: &mut dyn Write, args: &[String]) -> Outcome {
    if !args.is_empty() {
        return Err(Fatal("chapters takes no arguments".into()));
    }
    for c in Chapter::ALL {
        let ranges = c
            .published_ranges()
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        let line = format!("{}\t{}\t{ranges}\n", c.letter(), c.title());
        if emit(out, &line)?.is_break() {
            break;
        }
    }
    Ok(true)
}

/// spec/06 rule 4.
fn cmd_standard(out: &mut dyn Write, args: &[String]) -> Outcome {
    let [id] = args else {
        return Err(Fatal("standard takes exactly one id".into()));
    };
    let s = standard(id).ok_or_else(|| Fatal(format!("{id}: no such standard")))?;
    emit_once(out, &format!("{}\t{}\tpage {}\n", s.id, s.title, s.page))
}

/// Separate the path without opening a potentially blocking input until
/// the command has validated its codes or query (spec/06 rule 6).
fn release_args(args: &[String]) -> Result<(&str, Vec<&str>), Fatal> {
    let mut path = None;
    let mut others = Vec::new();
    let mut rest = args.iter().map(String::as_str);
    while let Some(arg) = rest.next() {
        if arg != "--release" {
            others.push(arg);
        } else if path.is_some() {
            return Err(Fatal("--release is given once".into()));
        } else {
            path = rest.next();
        }
    }
    let path = path.ok_or_else(|| Fatal("expected --release <FILE>".into()))?;
    Ok((path, others))
}

fn load_release(path: &str) -> Result<Classification, Fatal> {
    let file = File::open(path).map_err(|e| Fatal(format!("{path}: {e}")))?;
    Classification::from_reader(BufReader::new(file)).map_err(|e| Fatal(format!("{path}: {e}")))
}

/// spec/06 rule 5.
fn cmd_title(out: &mut dyn Write, args: &[String]) -> Outcome {
    let (path, rest) = release_args(args)?;
    let codes = parse_codes(&rest)?;
    let release = load_release(path)?;
    let mut all_found = true;
    let mut output = ControlFlow::Continue(());
    for code in codes {
        // Later lookup misses still determine the exit status (spec/06 rule 5).
        let title = release.title(code);
        all_found &= title.is_some();
        if output.is_continue() {
            let text = title.unwrap_or("(not in release)");
            output = emit(out, &format!("{code}\t{text}\n"))?;
        }
    }
    Ok(all_found)
}

/// spec/06 rule 5.
fn cmd_search(out: &mut dyn Write, args: &[String]) -> Outcome {
    let (path, rest) = release_args(args)?;
    if rest.iter().all(|word| word.trim().is_empty()) {
        return Err(Fatal("expected search words".into()));
    }
    let release = load_release(path)?;
    for (code, t) in release.search(&rest.join(" ")) {
        if emit(out, &format!("{code}\t{t}\n"))?.is_break() {
            break;
        }
    }
    Ok(true)
}

/// A new seed for each run. The standard library keys `RandomState` from the
/// operating system's random source, which needs no dependency.
fn random_seed() -> u64 {
    RandomState::new().hash_one(())
}

/// spec/06 rule 7.
fn cmd_fake(out: &mut dyn Write, args: &[String]) -> Outcome {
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
                ));
            }
        }
    }
    let mut faker = Faker::with_seed(seed.unwrap_or_else(random_seed));
    for _ in 0..count.unwrap_or(1) {
        let codes: Vec<String> = faker.episode().iter().map(ToString::to_string).collect();
        if emit(out, &format!("{}\n", codes.join(" ")))?.is_break() {
            break;
        }
    }
    Ok(true)
}

fn dispatch(args: &[String], out: &mut dyn Write) -> Outcome {
    let Some((cmd, rest)) = args.split_first() else {
        return emit_once(out, USAGE);
    };
    let command: fn(&mut dyn Write, &[String]) -> Outcome = match cmd.as_str() {
        "-h" | "--help" | "help" => return emit_once(out, USAGE),
        "-V" | "--version" => return emit_once(out, VERSION),
        "parse" => cmd_parse,
        "check" => cmd_check,
        "chapters" => cmd_chapters,
        "standard" => cmd_standard,
        "title" => cmd_title,
        "search" => cmd_search,
        "fake" => cmd_fake,
        other => return Err(Fatal(format!("unknown command {other:?}\n{USAGE}"))),
    };
    if rest.iter().any(|arg| arg == "--help" || arg == "-h") {
        return emit_once(out, USAGE);
    }
    command(out, rest)
}

fn emit_once(to: &mut dyn Write, text: &str) -> Outcome {
    emit(to, text).map(|_| true)
}

/// Stop producing records once the reader closes the pipe (spec/06 rule 6).
fn emit(to: &mut dyn Write, text: &str) -> Result<ControlFlow<()>, Fatal> {
    match to.write_all(text.as_bytes()).and_then(|()| to.flush()) {
        Ok(()) => Ok(ControlFlow::Continue(())),
        Err(e) if e.kind() == ErrorKind::BrokenPipe => Ok(ControlFlow::Break(())),
        Err(e) => Err(Fatal(format!("cannot write output: {e}"))),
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
    match args.and_then(|args| dispatch(&args, &mut std::io::stdout().lock())) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(Fatal(msg)) => {
            let _ignored = writeln!(std::io::stderr(), "opcs: {msg}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Failing(ErrorKind);

    impl Write for Failing {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(self.0.into())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn only_a_broken_pipe_is_ignored_rule_6() {
        assert!(emit(&mut Failing(ErrorKind::BrokenPipe), "x").is_ok());
        let Fatal(message) = emit(&mut Failing(ErrorKind::StorageFull), "x").unwrap_err();
        assert!(message.starts_with("cannot write output: "), "{message}");
        assert!(emit(&mut Failing(ErrorKind::StorageFull), "").is_ok());
    }

    struct ClosingReader {
        on_flush: bool,
        closed: bool,
    }

    impl Write for ClosingReader {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if self.closed {
                return Err(ErrorKind::StorageFull.into());
            }
            if self.on_flush {
                return Ok(bytes.len());
            }
            self.closed = true;
            Err(ErrorKind::BrokenPipe.into())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            self.closed = true;
            Err(ErrorKind::BrokenPipe.into())
        }
    }

    #[test]
    fn stop_writing_but_keep_the_whole_request_status_rule_6() {
        let path = std::env::temp_dir().join(format!("opcs-cli-pipe-{}.txt", std::process::id()));
        std::fs::write(&path, "A011\tsample one\nA012\tsample two\n").unwrap();
        let file = path.to_str().unwrap();
        for (args, success) in [
            (&["parse", "A011", "A012"][..], true),
            (&["chapters"], true),
            (&["fake", "--count", "2"], true),
            (&["search", "--release", file, "sample"], true),
            (&["title", "--release", file, "A011", "A012"], true),
            (&["title", "--release", file, "A011", "A013"], false),
            // A warning followed by an error.
            (&["check", "M53.3", "E07.8"], false),
        ] {
            let args: Vec<_> = args.iter().map(ToString::to_string).collect();
            for on_flush in [false, true] {
                let mut reader = ClosingReader {
                    on_flush,
                    closed: false,
                };
                assert_eq!(dispatch(&args, &mut reader).ok(), Some(success), "{args:?}");
                assert!(reader.closed);
            }
        }
        std::fs::remove_file(path).unwrap();
    }
}
