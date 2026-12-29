// The static 404 page has no server load data. Resolve the same chapter links
// for both the header and the home page from the peer IDs at build time.
import { DEFAULT_LOCALE, isLocale, type Locale } from '#lib/i18n.js';

export function chapterLinks(ids: Record<string, string>): Map<Locale, string> {
	const chapter = ids[`/locales/${DEFAULT_LOCALE}/topics/chapters/.locale-peer-id`]?.trim();
	if (!chapter) throw new Error('Missing canonical chapters peer ID');
	const links = new Map<Locale, string>();
	for (const [path, id] of Object.entries(ids)) {
		if (id.trim() !== chapter) continue;
		const [, , locale, , slug] = path.split('/');
		if (isLocale(locale)) links.set(locale, `/locales/${locale}/${encodeURIComponent(slug.normalize('NFC'))}/`);
	}
	return links;
}

const links = chapterLinks(
	import.meta.glob<string>('/locales/*/topics/*/.locale-peer-id', {
		eager: true,
		query: '?raw',
		import: 'default'
	})
);

export function chaptersHref(locale?: Locale): string {
	if (!locale) return '/chapters';
	const href = links.get(locale);
	if (!href) throw new Error(`Missing chapters translation for ${locale}`);
	return href;
}
