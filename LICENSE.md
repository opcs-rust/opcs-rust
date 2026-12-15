# License

**SPDX-License-Identifier: `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0`**

This repository contains **code only**. You may use it under **any one** of
seven licenses, at your option: the MIT License, the Apache License 2.0, the
BSD 3-Clause License, the GNU General Public License v2.0 only, the GNU General
Public License v3.0 only, the UK Open Government Licence v3.0, or the Creative
Commons Attribution Share Alike 4.0 International license. The
choice is the recipient's, so that this code can be used in the widest possible
range of downstream projects, including GPL-licensed and proprietary clinical
systems that OPCS-4 tooling typically has to live beside. Custom license
terms are available by arrangement.

| License | SPDX identifier | Full text |
|---|---|---|
| [MIT](https://opensource.org/license/mit) | [`MIT`](https://spdx.org/licenses/MIT.html) | [LICENSE-MIT](LICENSE-MIT), [LICENSES/mit/index.md](LICENSES/mit/index.md) |
| [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0) | [`Apache-2.0`](https://spdx.org/licenses/Apache-2.0.html) | [LICENSE-APACHE](LICENSE-APACHE), [LICENSES/apache-2.0/index.md](LICENSES/apache-2.0/index.md) |
| [BSD 3-Clause License](https://opensource.org/license/bsd-3-clause) | [`BSD-3-Clause`](https://spdx.org/licenses/BSD-3-Clause.html) | [LICENSES/bsd-3-clause/index.md](LICENSES/bsd-3-clause/index.md) |
| [GNU General Public License v2.0](https://www.gnu.org/licenses/old-licenses/gpl-2.0-standalone.html) | [`GPL-2.0-only`](https://spdx.org/licenses/GPL-2.0-only.html) | [LICENSES/gpl-2.0-only/index.md](LICENSES/gpl-2.0-only/index.md) |
| [GNU General Public License v3.0](https://www.gnu.org/licenses/gpl-3.0-standalone.html) | [`GPL-3.0-only`](https://spdx.org/licenses/GPL-3.0-only.html) | [LICENSES/gpl-3.0-only/index.md](LICENSES/gpl-3.0-only/index.md) |
| [UK Open Government Licence v3.0](https://www.nationalarchives.gov.uk/doc/open-government-licence/version/3/) | [`OGL-UK-3.0`](https://spdx.org/licenses/OGL-UK-3.0.html) | [LICENSES/ogl-uk-3.0/index.md](LICENSES/ogl-uk-3.0/index.md) |
| [Creative Commons Attribution Share Alike 4.0 International](https://creativecommons.org/licenses/by-sa/4.0/) | [`CC-BY-SA-4.0`](https://spdx.org/licenses/CC-BY-SA-4.0.html) | [LICENSES/cc-by-sa-4.0/index.md](LICENSES/cc-by-sa-4.0/index.md) |

| | |
|---|---|
| SPDX expression | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0` |
| Declared in | `[workspace.package] license` in [`Cargo.toml`](Cargo.toml), inherited by every published crate |
| Copyright holder | Joel Parker Henderson (joel@joelparkerhenderson.com) |

History: until this change the expression was `Apache-2.0 OR MIT`. The
authoritative list is [spec/licenses/index.md](spec/licenses/index.md).

## What "OR" means

You choose. The expression is disjunctive: a recipient may comply with
**any one** of the seven licenses, not several, and need not say which. Take
Apache-2.0 for its express patent grant and explicit contribution clause; MIT
or BSD-3-Clause for the shortest notice obligation; GPL-2.0-only or
GPL-3.0-only for copyleft compatibility; OGL-UK-3.0 for UK public-sector
reuse; CC-BY-SA-4.0 for attribution, share-alike reuse.
Choosing one does not require the conditions of the others. Note that
CC-BY-SA-4.0 requires adaptations to be shared under the same license, and the
GPL licenses are copyleft: those conditions apply only if you choose them.

If your tooling needs a single identifier and cannot express a choice, any
one of the seven identifiers alone is a correct and sufficient statement of
the terms you have accepted.

The `LICENSES/` directory holds one directory per license in the expression,
named by the lowercase SPDX identifier, each with the full text in `index.md`
(for example `LICENSES/mit/index.md`). The texts are the SPDX license-list
texts, with the MIT and BSD-3-Clause copyright lines filled in; the root
`LICENSE-APACHE` and `LICENSE-MIT` carry the same Apache-2.0 and MIT texts.

## Scope: what this license covers

It covers everything in this repository that this project wrote: the Rust
source in the workspace crates, the specifications in `spec/`, the
documentation, and the build and CI configuration. The website in
`opcs-rust.github.io/` is licensed Apache-2.0 only (see its own `LICENSE`).

## Scope: what it does not cover

**OPCS-4 classification content is not licensed by this file, and is not
distributed here.** The OPCS-4 Tabular List and Alphabetical Index are
published by NHS England (distributed via TRUD) under their own terms.
Nothing in this repository grants you any right to that content, and
`.gitignore` blocks `data/` and `OPCS4*.txt` so it cannot arrive here by
accident.

The small set of published facts this code needs to work — chapter titles
and ranges, retired and paused code lists, and the identifiers, titles and
page numbers of the Index of Standards — are transcribed from *National
Clinical Coding Standards OPCS-4 (2026)*, Copyright © 2026 NHS England, for
interoperability and citation. Category relationships and the F and N
ranges come from the OPCS-4.11 Tabular List (© NHS England). Copyright in
those publications remains with NHS England.

This project is an independent work: it is not affiliated with, endorsed
by, or certified by NHS England.

## Third-party code and dependencies

The published crates have zero external dependencies,
dev-dependencies included (see rule 2 in [CLAUDE.md](CLAUDE.md)). The
software bill of materials for anything you consume from crates.io is this
crate, under the seven-way choice above, and the Rust standard library.

## Contributions

Unless you state otherwise, any contribution you intentionally submit for
inclusion in this work, as defined in the Apache-2.0 license, is licensed
as above (the recipient may choose any one of the seven), with no additional
terms or conditions: inbound equals outbound.
