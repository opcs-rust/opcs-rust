# spec/

Project-local distillation of the normative sources this workspace implements.
Code and doc comments cite these files (e.g. "per spec/03-sequencing.md"), and
rules are cited as `spec/NN rule M`.

Primary source — [National Clinical Coding Standards OPCS-4 (2026), version
13.1, April 2026](https://classbrowser.nhs.uk/ref_books/OPCS-4.11_NCCS-2026.pdf),
© NHS England. This workspace targets OPCS-4.11. The [NHS Classifications
Browser](https://classbrowser.nhs.uk/) supplies the missing chapter ranges, one retired code
and the principal/extended category relationships described in spec/02.
Update the specs before changing the edition implemented in code.

| File | Covers |
|---|---|
| [01-code-structure.md](01-code-structure.md) | Category and code syntax (PRule 4) |
| [02-chapters.md](02-chapters.md) | The 24 chapters, ranges, overflow and extended categories (PRule 3, PRule 5) |
| [03-sequencing.md](03-sequencing.md) | Sequencing and usage checks (PRule 5, PRule 6, PRule 7, PGCS14, PGCS16, PCSZ2, Appendix 1) |
| [04-standards.md](04-standards.md) | The Index of Standards table |
| [05-release-file.md](05-release-file.md) | Loading a codes-and-titles release file |
| [06-cli.md](06-cli.md) | The `opcs` command-line tool |
| [07-fake.md](07-fake.md) | Synthetic episodes (`opcs-fake`) |
| [08-crates.md](08-crates.md) | The crates and the facade's features |
| [containerization-with-podman/](containerization-with-podman/index.md) | Rootless Podman, OCI images, supply-chain independence, and verification |
| [locale/index.md](locale/index.md) | The website's locales |
| [locales-for-global-sharing-with-svelte/](locales-for-global-sharing-with-svelte/index.md) | How sites are localized |
| [monorepo-github-pages/](monorepo-github-pages/index.md) | Publishing the website via git subtree |
| [tests/optimizations/](tests/optimizations/index.md) | Local CI, nextest profiles, change classification, and pre-push deduplication |

No Tabular List titles or Alphabetical Index entries are included.
