import type { PageServerLoad } from './$types';
import { home, peers } from '#lib/server/content.js';
import { DEFAULT_LOCALE } from '#lib/i18n.js';

export const load: PageServerLoad = () => ({
	title: 'opcs — OPCS-4 for Rust',
	description:
		'A Rust crate for OPCS-4, the UK classification of interventions and procedures: code parsing, chapters and overflow categories, NCCS sequencing checks, and a release-file loader — zero external dependencies.',
	peers: peers(home(DEFAULT_LOCALE).peerId)
});
