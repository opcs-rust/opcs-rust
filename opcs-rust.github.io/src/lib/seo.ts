// Canonical and alternate URLs for search engines, per spec/locale/index.md.

import { DEFAULT_LOCALE, LOCALES, bcp47 } from '#lib/i18n.js';

export const SITE_ORIGIN = 'https://opcs-rust.github.io';

/** The one path to index for a page: the default locale's pages are also served at `/` and `/chapters`. */
export function canonicalPath(path: string): string {
	const root = `/locales/${DEFAULT_LOCALE}/`;
	return path.startsWith(root) ? `/${path.slice(root.length).replace(/\/$/, '')}` : path;
}

export const canonicalUrl = (path: string): string => SITE_ORIGIN + canonicalPath(path);

/** `hreflang` alternates for a page, from its peers (locale → path). */
export function alternates(peers: Record<string, string>): { hreflang: string; href: string }[] {
	const out = LOCALES.filter((l) => peers[l]).map((l) => ({ hreflang: bcp47(l), href: canonicalUrl(peers[l]) }));
	const fallback = peers[DEFAULT_LOCALE];
	return fallback ? [...out, { hreflang: 'x-default', href: canonicalUrl(fallback) }] : out;
}

/** A sitemap of these paths, each listed once at its canonical URL. */
export function sitemap(paths: string[]): string {
	const urls = [...new Set(paths.map(canonicalUrl))];
	return `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${urls.map((u) => `  <url><loc>${encodeURI(decodeURI(u))}</loc></url>`).join('\n')}
</urlset>
`;
}
