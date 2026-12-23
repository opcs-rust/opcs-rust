import type { EntryGenerator, PageServerLoad } from './$types';
import { LOCALES } from '#lib/i18n.js';
import { home, peers, topics } from '#lib/server/content.js';

export const entries: EntryGenerator = () => LOCALES.map((locale) => ({ locale }));

export const load: PageServerLoad = ({ params }) => {
	const doc = home(params.locale);
	// The chapters topic is the one whose peer id matches the canonical "chapters".
	const chapters = topics(params.locale)[0];
	return { doc, description: doc.description, chaptersHref: chapters?.href ?? doc.href, peers: peers(doc.peerId) };
};
