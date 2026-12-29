# Monorepo GitHub pages

Goal: publish Monorepo GitHub pages by using the monorepo git subtree to export a sibling read-only repo.

This project is a monorepo: `~/git/<organization>/<repo>`

This project contains a GitHub pages subproject: `~/git/<organization>/<repo>/<repo>.github.io`

The GitHub pages subproject uses:

- [GitHub Pages](https://pages.github.com/)
- [SvelteKit](https://svelte.dev/docs/kit/)
- [Lily Design System](https://github.com/LilyDesignSystem/lily-design-system)

## Publish

To publish the GitHub pages subproject, use git subtree to derive a sibling top-level read-only export project: `~/git/<organization>/<repo>.github.io`

## Maintenance

Always maintain the GitHub pages subproject: `~/git/<organization>/<repo>/<repo>.github.io`

To maintain the sibling top-level read-only export project, always use git subtree; never work directly in: `~/git/<organization>/<repo>.github.io`

## Verification requirements

Before splitting, reject tracked changes and untracked files under the site and require a clean export checkout on main.

The split commit's tree must match the site's tree at the source commit.
Allow an initial export, a fast-forward or a repeat of the same export.
Stop before pushing if the export branch is ahead of the split or has
diverged. Push the verified split commit explicitly to the remote's
`refs/heads/main` without forcing the update.
