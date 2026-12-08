import type { LayoutLoad } from './$types';

// Prerender every route to a static file for the adapter-static / GitHub Pages build.
export const prerender = true;

// `page.data.title` convention: every route's `data` carries a `title`; a
// route's own +page.ts overrides it.
export const load: LayoutLoad = () => {
	return {
		title: 'opcs — OPCS-4 for Rust'
	};
};
