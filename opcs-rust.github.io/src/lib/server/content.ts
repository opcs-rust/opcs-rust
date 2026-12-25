// Reads the per-locale content tree, per
// spec/locales-for-global-sharing-with-svelte/index.md:
//
//   locales/<code>/index.md + .locale-peer-id         the locale's home page
//   locales/<code>/topics/<slug>/index.md + .locale-peer-id   one per topic
//
// Slugs are per-locale (native script allowed); "the same page" across
// locales is resolved by the byte-identical .locale-peer-id, never by slug.

import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { plainText, renderInline, renderMarkdown } from '#lib/markdown.js';
import { LOCALES, DEFAULT_LOCALE } from '#lib/i18n.js';

const ROOT = join(process.cwd(), 'locales');

export type Doc = {
	locale: string;
	/** '' for the locale home page. */
	slug: string;
	peerId: string;
	href: string;
	title: string;
	/** First paragraph, rendered inline. */
	subheadline: string;
	/** First paragraph as plain text, for the page's meta description. */
	description: string;
	/** Second paragraph (home only), rendered inline. */
	intro: string;
	/** Everything from the first ## heading (home) or after the first paragraph (topics). */
	body: string;
};

const hrefFor = (locale: string, slug: string): string =>
	slug ? `/locales/${locale}/${encodeURIComponent(slug)}/` : `/locales/${locale}/`;

function readDoc(locale: string, slug: string, dir: string, isHome: boolean): Doc {
	const md = readFileSync(join(dir, 'index.md'), 'utf8');
	const peerId = readFileSync(join(dir, '.locale-peer-id'), 'utf8').trim();
	const lines = md.split('\n');
	const titleLine = lines.findIndex((l) => l.startsWith('# '));
	const title = titleLine === -1 ? slug : lines[titleLine].slice(2).trim();
	const rest = lines.slice(titleLine + 1).join('\n').trim();
	const blocks = rest.split(/\n\s*\n/);
	const isPara = (b: string | undefined) => !!b && !/^(#{1,3} |- |\||```)/.test(b);
	const subheadline = isPara(blocks[0]) ? blocks.shift()! : '';
	const intro = isHome && isPara(blocks[0]) ? blocks.shift()! : '';
	return {
		locale,
		slug,
		peerId,
		href: hrefFor(locale, slug),
		title,
		subheadline: renderInline(subheadline.replace(/\s+/g, ' ')),
		description: plainText(subheadline),
		intro: renderInline(intro.replace(/\s+/g, ' ')),
		body: renderMarkdown(blocks.join('\n\n'))
	};
}

/** The locale's home page document. */
export const home = (locale: string): Doc => readDoc(locale, '', join(ROOT, locale), true);

/** The locale's topics, sorted by slug. */
export function topics(locale: string): Doc[] {
	const dir = join(ROOT, locale, 'topics');
	if (!existsSync(dir)) return [];
	return readdirSync(dir)
		.filter((s) => statSync(join(dir, s)).isDirectory())
		.sort()
		.map((slug) => readDoc(locale, slug.normalize('NFC'), join(dir, slug), false));
}

/** One topic by slug (NFC-compared), if it exists. */
export const topic = (locale: string, slug: string): Doc | undefined =>
	topics(locale).find((t) => t.slug === slug.normalize('NFC'));

/** Every locale's page with this peer id: locale → href. */
export function peers(peerId: string): Record<string, string> {
	const out: Record<string, string> = {};
	for (const l of LOCALES) {
		const doc = home(l).peerId === peerId ? home(l) : topics(l).find((t) => t.peerId === peerId);
		if (doc) out[l] = doc.href;
	}
	return out;
}

/** The canonical locale's topic with a given slug (for the root English routes). */
export const canonicalTopic = (slug: string): Doc | undefined => topic(DEFAULT_LOCALE, slug);

/** Find the chapters translation even when another topic sorts before it. */
export function chaptersHref(docs: Doc[]): string {
	const id = canonicalTopic('chapters')?.peerId;
	const chapters = docs.find((doc) => doc.peerId === id);
	if (!chapters) throw new Error('Missing chapters translation');
	return chapters.href;
}

/** Every page URL under one locale. */
export const localeUrls = (locale: string): string[] => [hrefFor(locale, ''), ...topics(locale).map((t) => t.href)];
