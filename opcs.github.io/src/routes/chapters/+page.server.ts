import type { PageServerLoad } from './$types';
import { canonicalTopic, peers } from '#lib/server/content.js';

export const load: PageServerLoad = () => {
	const t = canonicalTopic('chapters');
	return { title: 'OPCS-4 chapters — opcs', peers: t ? peers(t.peerId) : {} };
};
