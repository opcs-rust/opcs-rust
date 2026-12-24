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
