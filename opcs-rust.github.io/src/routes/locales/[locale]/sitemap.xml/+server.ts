import { error } from '@sveltejs/kit';
import type { EntryGenerator, RequestHandler } from './$types';
import { LOCALES, isLocale } from '#lib/i18n.js';
import { localeUrls } from '#lib/server/content.js';

export const prerender = true;
export const trailingSlash = 'never';

export const entries: EntryGenerator = () => LOCALES.map((locale) => ({ locale }));

const ORIGIN = 'https://opcs-rust.github.io';

const urlset = (paths: string[]): string =>
	`<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${paths.map((p) => `  <url><loc>${ORIGIN}${encodeURI(decodeURI(p))}</loc></url>`).join('\n')}
</urlset>
`;

const xml = (body: string) => new Response(body, { headers: { 'Content-Type': 'application/xml' } });

export const GET: RequestHandler = ({ params }) => {
	if (!isLocale(params.locale)) error(404, 'Unknown locale');
	return xml(urlset(localeUrls(params.locale)));
};
