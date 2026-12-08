import type { PageServerLoad } from './$types';
import { home, peers } from '#lib/server/content.js';
import { DEFAULT_LOCALE } from '#lib/i18n.js';

export const load: PageServerLoad = () => ({
	title: 'opcs — OPCS-4 for Rust',
	peers: peers(home(DEFAULT_LOCALE).peerId)
});
