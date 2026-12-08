import { error } from '@sveltejs/kit';
import type { LayoutServerLoad } from './$types';
import { isLocale, ui } from '#lib/i18n.js';
import { home, topics } from '#lib/server/content.js';

export const trailingSlash = 'always';

// Supplies this locale's own wordmark/title and topic links; SvelteKit merges
// this over the root layout's canonical English title for every route under
// /locales/<locale>/.
export const load: LayoutServerLoad = ({ params }) => {
	if (!isLocale(params.locale)) error(404, 'Unknown locale');
	const h = home(params.locale);
	return {
		locale: params.locale,
		title: `opcs — ${ui(params.locale).wordmark}`,
		homeHref: h.href,
		topicLinks: topics(params.locale).map((t) => ({ href: t.href, title: t.title, slug: t.slug }))
	};
};
