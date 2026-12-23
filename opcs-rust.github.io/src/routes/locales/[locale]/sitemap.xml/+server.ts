import { error } from '@sveltejs/kit';
import type { EntryGenerator, RequestHandler } from './$types';
import { LOCALES, isLocale } from '#lib/i18n.js';
import { sitemap } from '#lib/seo.js';
import { localeUrls } from '#lib/server/content.js';

export const prerender = true;
export const trailingSlash = 'never';

export const entries: EntryGenerator = () => LOCALES.map((locale) => ({ locale }));

export const GET: RequestHandler = ({ params }) => {
	if (!isLocale(params.locale)) error(404, 'Unknown locale');
	return new Response(sitemap(localeUrls(params.locale)), {
		headers: { 'Content-Type': 'application/xml' }
	});
};
