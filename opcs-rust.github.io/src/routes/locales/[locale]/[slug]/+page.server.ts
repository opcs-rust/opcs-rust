import { error } from '@sveltejs/kit';
import type { EntryGenerator, PageServerLoad } from './$types';
import { LOCALES } from '#lib/i18n.js';
import { peers, topic, topics } from '#lib/server/content.js';

export const entries: EntryGenerator = () =>
	LOCALES.flatMap((locale) => topics(locale).map((t) => ({ locale, slug: t.slug })));

export const load: PageServerLoad = ({ params }) => {
	const doc = topic(params.locale, params.slug);
	if (!doc) error(404, 'Not found');
	return { doc, description: doc.description, title: `${doc.title} — opcs`, peers: peers(doc.peerId) };
};
