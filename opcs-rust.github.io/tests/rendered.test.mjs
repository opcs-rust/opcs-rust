// Run after prerendering. Check the metadata that actually ships.
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { sep } from 'node:path';
import { test } from 'node:test';

test('rendered JSON-LD agrees with the canonical links, breadcrumbs and chapter rows', () => {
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
			const chapters = entity('ItemList').itemListElement;
			assert.equal(chapters.length, 24, path);
			const visible = html.replace(/<!--.*?-->/gs, '').replaceAll('&amp;', '&');
			const rows = [...visible.matchAll(/<th scope="row"><code>(.*?)<\/code><\/th>\s*<td>(.*?)<\/td>\s*<td>(.*?)<\/td>/g)];
			assert.deepEqual(
				chapters.map(({ name, description }) => [name, description]),
				rows.map(([, letter, title, ranges]) => [`${letter}: ${title}`, ranges]),
				path
			);
			const home = path.startsWith('locales/') ? path.split('/').slice(0, 2).join('/') + '/' : '';
			const crumbs = entity('BreadcrumbList').itemListElement;
			assert.equal(crumbs[0].item, canonical(read(home + 'index.html')), path);
			assert.equal(crumbs[1].item, url, path);
		}
	}
});

test('the workspace table keeps links focusable without an outer tab stop', () => {
	const html = readFileSync('build/index.html', 'utf8');
	const workspace = html.match(/<h2 id="crates-heading">.*?<\/table>/s)?.[0];
	assert.ok(workspace);
	assert.doesNotMatch(workspace, /tabindex=/);
	assert.equal([...workspace.matchAll(/<th scope="row">\s*<a href=/g)].length, 4);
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

test('reference tables have column and row headers on every page', () => {
	for (const file of readdirSync('build', { recursive: true })) {
		if (!file.endsWith('.html') || file === '404.html') continue;
		const html = readFileSync(`build/${file}`, 'utf8').replace(/<!--.*?-->/gs, '');
		const tables = [...html.matchAll(/<table\b.*?<\/table>/gs)];
		assert.ok(tables.length, file);
		for (const [table] of tables) {
			assert.doesNotMatch(table, /role="grid(cell)?"/, file);
			assert.match(table, /<thead>\s*<tr>\s*<th scope="col">/, file);
			const body = table.match(/<tbody>(.*?)<\/tbody>/s)[1];
			for (const [, row] of body.matchAll(/<tr>(.*?)<\/tr>/gs)) {
				assert.match(row, /^\s*<th scope="row">.*?<\/th>\s*<td>/s, file);
			}
		}
	}
});

test('theme and text-size options are translated on every page', () => {
	const choices = (html) => [...html.matchAll(/<li class="(?:theme|text-size)-picker-option"[^>]*>(.*?)<\/li>/g)]
		.map(([, label]) => label);
	const english = choices(readFileSync('build/index.html', 'utf8'));
	assert.equal(english.length, 6);
	for (const file of readdirSync('build', { recursive: true })) {
		if (!file.endsWith('.html') || file === '404.html') continue;
		const labels = choices(readFileSync(`build/${file}`, 'utf8'));
		assert.equal(new Set(labels).size, 6, file);
		const locale = file.split(sep)[1] ?? 'en-us';
		if (locale.startsWith('en-')) assert.deepEqual(labels, english, file);
		else assert.ok(labels.every((label) => label.trim() && !english.includes(label)), file);
	}
});
