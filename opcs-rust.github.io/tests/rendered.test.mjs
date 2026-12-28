// Run after prerendering. Check the metadata that actually ships.
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { sep } from 'node:path';
import { test } from 'node:test';

test('rendered JSON-LD agrees with the canonical links and breadcrumbs', () => {
	const read = (path) => readFileSync(`build/${path}`, 'utf8');
	const canonical = (html) => html.match(/<link rel="canonical" href="([^"]+)"/)?.[1];
	const paths = readdirSync('build', { recursive: true }).map((path) => path.split(sep).join('/'));
	assert.ok(paths.includes('locales/en-us/chapters/index.html'));
	for (const path of paths) {
		if (!path.endsWith('.html') || path === '404.html') continue;
		const html = read(path);
		const url = canonical(html);
		assert.ok(url, path);
		const script = html.match(/<script type="application\/ld\+json">([^]*?)<\/script>/)?.[1];
		assert.ok(script, path);
		const graph = JSON.parse(script)['@graph'];
		const entity = (type) => graph.find((entry) => entry['@type'] === type);
		if (entity('FAQPage')) {
			assert.equal(entity('FAQPage')['@id'], `${url}#faq`, path);
		} else {
			assert.equal(entity('WebPage').url, url, path);
			assert.equal(entity('WebPage')['@id'], `${url}#webpage`, path);
			const home = path.startsWith('locales/') ? path.split('/').slice(0, 2).join('/') + '/' : '';
			const crumbs = entity('BreadcrumbList').itemListElement;
			assert.equal(crumbs[0].item, canonical(read(home + 'index.html')), path);
			assert.equal(crumbs[1].item, url, path);
		}
	}
});

test('every home page renders the apt command from the agent map', () => {
	const { install, locales } = JSON.parse(readFileSync('build/llms.json', 'utf8'));
	for (const path of ['index.html', ...locales.map((code) => `locales/${code}/index.html`)]) {
		const html = readFileSync(`build/${path}`, 'utf8');
		const commands = [...html.matchAll(/<pre [^>]*tabindex="0"[^>]*><code[^>]*>(.*?)<\/code><\/pre>/gs)]
			.map((match) => match[1].replaceAll('&quot;', '"'));
		assert.ok(commands.includes(install.apt.command), path);
	}
});
