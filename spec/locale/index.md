# Locales

How the website (`opcs-rust.github.io/`) is translated, per
[spec/locales-for-global-sharing-with-svelte](../locales-for-global-sharing-with-svelte/index.md).

## Locales

| Code | Label | Chapters slug | Notes |
|---|---|---|---|
| `en-us` | English (United States) | `chapters` | Source text; American spelling. Canonical: also served at `/` and `/chapters`. |
| `en-001` | English (World) | `chapters` | Copy of en-us, adjusted to en-gb. |
| `en-gb` | English (United Kingdom) | `chapters` | British spelling (UI: "Colour theme"). |
| `zh-cn` | 普通话（中国） | `章节` | Simplified Chinese. |
| `zh-001` | 普通话（世界） | `章节` | Copy of zh-cn. |
| `hi-in` | हिन्दी (भारत) | `अध्याय` | |
| `hi-001` | हिन्दी (विश्व) | `अध्याय` | Copy of hi-in. |
| `cy-gb` | Cymraeg (Y Deyrnas Unedig) | `penodau` | NHS → GIG in running text; "NHS England" kept as a proper noun. |
| `cy-001` | Cymraeg (Y Byd) | `penodau` | Copy of cy-gb. |
| `ar-eg` | العربية (مصر) | `الفصول` | Modern Standard Arabic; `dir="rtl"`. |
| `ar-001` | العربية (العالم) | `الفصول` | Copy of ar-eg. |

## Where things live

- Content: `opcs-rust.github.io/locales/<code>/index.md` (home) and
  `opcs-rust.github.io/locales/<code>/topics/<slug>/index.md` (topics), each with
  a `README.md` symlink and a `.locale-peer-id`.
- Peer ids: home `5ca140dc8ae55597bdadeeda3719c875`, chapters
  `90cf02e3371baa330281d36acffea9db` — byte-identical in every locale.
- UI chrome: `opcs-rust.github.io/src/lib/i18n.ts` (`LOCALE_LABELS`, `ui(locale)`).
- Structured data: `opcs-rust.github.io/src/lib/schema.ts` emits Schema.org JSON-LD (`SoftwareSourceCode`, `WebSite`, `FAQPage`, `WebPage`, `BreadcrumbList`, and `ItemList`) across the 5 languages / 11 locales.
- Agent maps: `opcs-rust.github.io/static/llms.txt` and `opcs-rust.github.io/static/llms.json`.
- Routes: `/locales/<code>/`, `/locales/<code>/<slug>/`, `/locales/<code>/sitemap.xml`;
  site-wide `/sitemap.xml`.

## Search metadata and navigation

- Every page has a translated meta description, which is not its title, a
  canonical link, an `hreflang` alternate for each peer locale with
  `x-default` for en-us, and Open Graph tags (`src/lib/seo.ts` and the root
  layout).
- The canonical URLs of the en-us pages are `/` and `/chapters`. Sitemaps list
  only canonical URLs, and `robots.txt` names the site-wide one. JSON-LD page
  IDs, URLs and breadcrumbs use those same canonical URLs.
- The header and home page find the translated chapters topic by the peer
  ID of the canonical chapters topic, independent of slug order.
- Unknown paths get `404.html`, in the language of the path's locale. It is not
  indexed. Its header links to the same locale's home page and chapters
  topic even when no page data is available.
- The locale picker navigates only when the locale changes, never on load.
- Translate the theme and text-size choices as well as the button labels.
  Keep their stored values stable when switching languages. The four header
  menus open below the controls without shifting the content. Keep choices
  reachable at 320 CSS pixels and with enlarged text in both directions.
- At 320 CSS pixels with up to 200% text, wrap prose, inline API names and
  cards within the viewport. Code blocks and reference tables can scroll
  independently.
- Code blocks and tables that scroll sideways take keyboard focus.
- Use native tables for the chapter, sequencing and crate lists. Mark column
  headings with `scope="col"` and the first cell of each body row with
  `scope="row"` so screen readers can identify the chapter, standard or
  crate when moving down a column. Wrap the crate table to fit its
  container. Keep its links in the tab order without a focusable wrapper
  that can interrupt cell navigation. The chapter list in JSON-LD must match the
  visible rows in the page's language.

## Sequencing guidance

The PGCS14 row and FAQ describe the warning in spec/03 rule 2. The ordering
rule applies to the same intervention. The checker cannot determine that
association from the codes alone. Harvest and biopsy codes start a new
sequence within the group.

## Kept untranslated

Proper nouns and identifiers: OPCS-4, NHS England, TRUD, Rust, crate and
API names (`opcs`, `Classification::from_reader`), standard ids
(`PRule 7`, `PGCS14`, `PGCS16`, `PCSZ2`, `Appendix 1`), and code text in code
blocks (comments are translated). The website tests compare every page with its
en-us peer: the code, the external links, and the numbers of headings, list
items and table cells must match.

## Adding a locale

1. Add the code to `LOCALES`, a label to `LOCALE_LABELS`, and a `Ui` in
   `src/lib/i18n.ts`.
2. Create `locales/<code>/` with `index.md`, `README.md` → `index.md`, and
   the shared home `.locale-peer-id`; the same under `topics/<native slug>/`
   with the chapters peer id.
3. `pnpm run check && pnpm run test && pnpm run build`, then check links and the hero.
