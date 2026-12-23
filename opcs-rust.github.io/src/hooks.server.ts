import type { Handle } from '@sveltejs/kit/hooks';
import { bcp47, dirOf, localeFromPath, DEFAULT_LOCALE } from '#lib/i18n.js';

// Set <html lang dir> for each prerendered page: a /locales/<code>/ page gets
// its own locale; everything else is the canonical English.
export const handle: Handle = ({ event, resolve }) => {
	const locale = localeFromPath(event.url.pathname) ?? DEFAULT_LOCALE;
	return resolve(event, {
		transformPageChunk: ({ html }) =>
			html.replace('<html lang="en">', `<html lang="${bcp47(locale)}" dir="${dirOf(locale)}">`)
	});
};
