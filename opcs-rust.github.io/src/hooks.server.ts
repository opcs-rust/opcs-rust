import type { Handle } from '@sveltejs/kit/hooks';
import { bcp47, dirOf, isLocale, DEFAULT_LOCALE } from '#lib/i18n.js';

// Set <html lang dir> for each prerendered page: a /locales/<code>/ page gets
// its own locale; everything else is the canonical English.
export const handle: Handle = ({ event, resolve }) => {
	const m = event.url.pathname.match(/^\/locales\/([^/]+)(?:\/|$)/);
	const locale = m && isLocale(m[1]) ? m[1] : DEFAULT_LOCALE;
	return resolve(event, {
		transformPageChunk: ({ html }) =>
			html.replace('<html lang="en">', `<html lang="${bcp47(locale)}" dir="${dirOf(locale)}">`)
	});
};
