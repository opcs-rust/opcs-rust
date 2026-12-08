# spec/

Project-local distillation of the normative sources this workspace implements.
Code and doc comments cite these files (e.g. "per spec/03-sequencing.md"), and
rules are cited as `spec/NN rule M`.

Primary source: *National Clinical Coding Standards OPCS-4 (2025), version 12.0, April 2025, © NHS England — https://classbrowser.nhs.uk/ref_books/OPCS-4.10_NCCS-2025.pdf*. That publication accompanies OPCS-4.10. OPCS-4.11
(spring 2026) and its NCCS (2026) may add categories and standards; where this
workspace transcribes published facts (chapter ranges, retired codes, the
standards index), they are the 2025 facts, and updating them is a spec change
first.

| File | Covers |
|---|---|
| [01-code-structure.md](01-code-structure.md) | Category and code syntax (PRule 4) |
| [02-chapters.md](02-chapters.md) | The 24 chapters, ranges, overflow categories (PRule 3, PRule 5) |
| [03-sequencing.md](03-sequencing.md) | Sequencing and usage checks (PRule 6, PRule 7, PGCS14, PCSZ2, Appendix 1) |
| [04-standards.md](04-standards.md) | The Index of Standards table |
| [05-release-file.md](05-release-file.md) | Loading a codes-and-titles release file |
| [06-cli.md](06-cli.md) | The `opcs` command-line tool |
| [locale/index.md](locale/index.md) | The website's locales |
| [locales-for-global-sharing-with-svelte/](locales-for-global-sharing-with-svelte/index.md) | How sites are localized |

Nothing here reproduces the OPCS-4 Tabular List or Alphabetical Index.
