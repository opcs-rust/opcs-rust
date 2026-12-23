import type { RequestHandler } from './$types';
import { LOCALES } from '#lib/i18n.js';
import { sitemap } from '#lib/seo.js';
import { localeUrls } from '#lib/server/content.js';

export const prerender = true;

export const GET: RequestHandler = () =>
	new Response(sitemap(['/', '/chapters', ...LOCALES.flatMap((l) => localeUrls(l))]), {
		headers: { 'Content-Type': 'application/xml' }
	});
