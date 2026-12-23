import type { PageServerLoad } from './$types';
import { canonicalTopic, peers } from '#lib/server/content.js';

export const load: PageServerLoad = () => {
	const t = canonicalTopic('chapters');
	return {
		title: 'OPCS-4 chapters — opcs',
		description: 'The 24 chapters of OPCS-4 with their published category ranges and overflow categories.',
		peers: t ? peers(t.peerId) : {}
	};
};
