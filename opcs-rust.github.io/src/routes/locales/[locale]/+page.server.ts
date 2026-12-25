import type { EntryGenerator, PageServerLoad } from './$types';
import { LOCALES } from '#lib/i18n.js';
import { home, peers } from '#lib/server/content.js';

export const entries: EntryGenerator = () => LOCALES.map((locale) => ({ locale }));

export const load: PageServerLoad = ({ params }) => {
	const doc = home(params.locale);
	return { doc, description: doc.description, title: doc.title, peers: peers(doc.peerId) };
};
