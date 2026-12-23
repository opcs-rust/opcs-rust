# Plan

What is left from the [2026-12-22 audit](docs/audits/2026-12-22.md). Items are
tracked in [tasks.md](tasks.md).

## 1. Release 0.3.1

- Every fix so far is compatible: no public item was removed or changed type.
- Follow the release procedure in [tasks.md](tasks.md). Move the "Unreleased"
  notes in [CHANGELOG.md](CHANGELOG.md) under the new version.
- Publish the website, so it does not describe checks that the released crate
  lacks.

## 2. Release 0.4.0

- D3 changes printed output and D7 changes the API. Do them together.
- For each: move the text from "Planned changes" in the spec into the numbered
  rules, change the code and tests, then check the item off.

## Needs the maintainer

- A real release file from TRUD, to prove the loader.
- Native speakers, to review the translations, including those added for the
  audit: the PGCS14 and PGCS16 rows, the FAQ and the 404 page.
- GitHub settings.

## Not planned

- Performance work (audit section F): no measured need.
