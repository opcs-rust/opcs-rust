# opcs-rust.github.io

Source for the GitHub Pages site of [`opcs`](https://github.com/opcs-rust/opcs-rust), a Rust crate for
OPCS-4 (UK OPCS Classification of Interventions and Procedures).

> [!NOTE]
> This directory lives in the `opcs-rust/opcs-rust` monorepo. `make publish`
> (from the monorepo root) exports it with `git subtree` to the sibling
> read-only repo `../opcs-rust.github.io` and pushes that to
> `opcs-rust/opcs-rust.github.io` — see `spec/monorepo-github-pages`.
> Never commit to the export repo directly.

Built with:

- [SvelteKit](https://svelte.dev/docs/kit) + Svelte 5, statically prerendered
  via [`@sveltejs/adapter-static`](https://svelte.dev/docs/kit/adapter-static)
- [Lily Design System](https://lilydesignsystem.github.io/) (Svelte 5
  editions) — see [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md)
- A custom theme in [`src/lib/theme.css`](src/lib/theme.css), with the
  theme picker's stylesheets in [`static/themes/`](static/themes)

Translated into 11 locales under `/locales/<code>/` — see
`spec/locale/index.md` in the monorepo. Content is in `locales/`, UI chrome
in `src/lib/i18n.ts`.

The crates table is generated from the workspace's `Cargo.toml` files by
`scripts/gen-crates.js`; the chapters table in `src/lib/chapters.ts`
mirrors `spec/02-chapters.md`.

## Develop

```sh
pnpm install
pnpm run dev
```

## Build

```sh
pnpm run build   # static output in build/
pnpm run preview
```

## Deploy

Pushing to `main` of the pages repo runs
[`.github/workflows/deploy.yml`](.github/workflows/deploy.yml), which
builds the site and publishes `build/` to GitHub Pages. Set the pages repo's
Pages source to "GitHub Actions".

## License

Site source is licensed [Apache-2.0](LICENSE).
