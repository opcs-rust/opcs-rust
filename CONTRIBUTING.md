# Contributing

Bug reports, corrections to coding rules and translations, and pull requests are
welcome. Report security problems privately: see [SECURITY.md](SECURITY.md).

## Report a wrong or missing rule

Open an issue with the codes in order, what `opcs check` prints, what you
expected, and the standard that says so, such as "PGCS12, page 49". Never include
patient data.

## Correct a translation

The website's pages are in `opcs-rust.github.io/locales/`, and its buttons and
labels are in `opcs-rust.github.io/src/lib/i18n.ts`. Reviews by native speakers
are especially useful. If you change what a page says, not only how it says it,
the same change is needed in every language
([spec/locale](spec/locale/index.md)).

## Check a local release file

If you have access to the [OPCS-4.11 data files on TRUD](https://isd.digital.nhs.uk/trud/users/guest/filters/61/categories/1/items/119/releases),
use the original **Codes and Titles TXT** file. Keep it outside the checkout
or under the ignored `data/` directory. From the workspace root, run

```sh
cargo test --offline -p opcs-core --test main -- --ignored --exact release_file::check_trud --nocapture < "/path/to/Codes and Titles.txt"
```

The check uses `Classification::from_reader` and prints counts of headings,
dotted and undotted codes, and codes lacking a matching heading. It needs
both headings and codes to exercise both row formats. A successful check
establishes parser compatibility with that input. It cannot establish the
edition, completeness or clinical accuracy of the data.

Record the release version and counts or the first error and line number.
Never paste any rows into a report or commit the file. If loading fails,
check [the format specification](spec/05-release-file.md) against the
original before changing the loader.

## Change the code

1. Change the specification in [spec/](spec/README.md) first, then the code that
   cites it, as `spec/NN rule M`.
2. Add a test. Use only small, hand-written rows: never commit content from an
   OPCS-4 release.
3. Add no dependencies, `unsafe` code or panics. The strict lints are deliberate.
4. Run `make ci-fast`. It needs [cargo-nextest](https://nexte.st/), and
   [pnpm](https://pnpm.io/) for the website.

[CLAUDE.md](CLAUDE.md) has the layout, every command and the full rules, for
people as well as agents.

## Licence

By contributing, you agree that your work is offered under the same choice of
licences as the project: see [LICENSE.md](LICENSE.md). The website is Apache-2.0.
