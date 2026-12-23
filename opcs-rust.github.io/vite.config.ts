import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

export default defineConfig({
	plugins: [
		sveltekit({
			dynamicCompileOptions: ({ filename }) => filename.includes('node_modules') ? undefined : { runes: true },

			// Static adapter: this is an org/user *.github.io site served from the
			// repo root, so no base path is needed and every route is prerendered
			// to a plain HTML file at build time.
			adapter: adapter({
				pages: 'build',
				assets: 'build',
				// GitHub Pages serves this for unknown paths; it shows src/routes/+error.svelte.
				fallback: '404.html',
				precompress: false,
				strict: true
			}),
			paths: { origin: 'https://opcs-rust.github.io' }
		})
	]
});
