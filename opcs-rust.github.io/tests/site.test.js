// Tests of the site's own modules, loaded through Vite so that `#lib` imports
// and TypeScript resolve as they do in the build. Run with `pnpm run test`.

import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { createServer } from 'vite';

let server;
let markdown;
let i18n;
let seo;
let content;
let chapters;

before(async () => {
	server = await createServer({
		server: { middlewareMode: true, hmr: false, ws: false },
		appType: 'custom',
		logLevel: 'error'
	});
	const load = (file) => server.ssrLoadModule(`/src/lib/${file}.ts`);
	[markdown, i18n, seo, content, chapters] = await Promise.all([
		load('markdown'),
		load('i18n'),
		load('seo'),
		load('server/content'),
		load('chapter-links')
	]);
});

after(() => server?.close());

test('inline markdown is escaped and rendered', () => {
	const { renderInline } = markdown;
	assert.equal(renderInline('a <b> & "c"'), 'a &lt;b&gt; &amp; &quot;c&quot;');
	assert.equal(renderInline('**x** `**<y>**`'), '<strong>x</strong> <code>**&lt;y&gt;**</code>');
	assert.equal(renderInline('[in](/a) [out](https://b.example/)'), '<a href="/a">in</a> <a href="https://b.example/" rel="external">out</a>');
	assert.equal(markdown.plainText('**x** `y`\n[z](/a)'), 'x y z');
});

test('block markdown renders every form the content uses', () => {
	const { renderMarkdown } = markdown;
	assert.equal(renderMarkdown('## A\n\n### B\r\ntext\nmore'), '<h2>A</h2>\n<h3>B</h3>\n<p>text more</p>');
	assert.equal(renderMarkdown('- a\n- b'), '<ul><li>a</li><li>b</li></ul>');
	assert.equal(
		renderMarkdown('```rust\nlet a = "<";\n\n## no\n```'),
		'<pre dir="ltr" tabindex="0"><code class="language-rust">let a = &quot;&lt;&quot;;\n\n## no</code></pre>'
	);
	assert.equal(
		renderMarkdown('| `A` | B |\n|---|---|\n| 1 | 2 |'),
		'<div class="table-scroll" role="region" aria-label="A, B" tabindex="0"><table><thead><tr><th scope="col"><code>A</code></th><th scope="col">B</th></tr></thead><tbody><tr><th scope="row">1</th><td>2</td></tr></tbody></table></div>'
	);
	// Unfinished or stray blocks must end, not loop.
	assert.equal(renderMarkdown('# stray'), '<h2>stray</h2>');
	assert.match(renderMarkdown('```\nopen'), /open<\/code><\/pre>$/);
});

test('every page has a peer in every locale, and the peers agree', () => {
	const { LOCALES } = i18n;
	for (const locale of LOCALES) {
		for (const doc of [content.home(locale), ...content.topics(locale)]) {
			const peers = content.peers(doc.peerId);
			assert.deepEqual(Object.keys(peers), [...LOCALES], doc.href);
			assert.equal(peers[locale], doc.href);
			assert.notEqual(doc.description, '', doc.href);
			assert.notEqual(doc.description, doc.title, doc.href);
			assert.doesNotMatch(doc.description, /[`*<>\[\]]/, doc.href);
		}
	}
	assert.deepEqual(content.peers('no such id'), {});
});

test('chapter navigation follows the peer ID even without page data on a 404', () => {
	const ids = {
		'/locales/cy-gb/topics/abc/.locale-peer-id': 'another',
		'/locales/cy-gb/topics/penodau/.locale-peer-id': 'same',
		'/locales/en-us/topics/chapters/.locale-peer-id': 'same'
	};
	assert.equal(chapters.chapterLinks(ids).get('cy-gb'), '/locales/cy-gb/penodau/');
	assert.throws(() => chapters.chapterLinks({}), /Missing canonical chapters/);
	assert.equal(chapters.chaptersHref(), '/chapters');
	const peers = content.peers(content.canonicalTopic('chapters').peerId);
	for (const locale of i18n.LOCALES) {
		assert.equal(chapters.chaptersHref(locale), peers[locale], locale);
	}
});

test('every translation keeps the commands, codes, links and structure', () => {
	// What a translation must not change. Comments in code blocks are translated,
	// word order moves inline code about, and links within the site are localized.
	const facts = ({ subheadline, intro, body }) => {
		const html = [subheadline, intro, body].join('\n');
		const all = (pattern) => [...html.matchAll(pattern)].map((match) => match[1]);
		return {
			blocks: all(/<code class="[^"]*">([^]*?)<\/code>/g).map((code) =>
				code.replace(/\s*(#|\/\/) .*$/gm, '').trim()
			),
			inline: all(/<code>(.*?)<\/code>/g).sort(),
			links: all(/href="(https?:[^"]*)"/g).sort(),
			structure: all(/<(h[23]|table|tr|th|td|li|pre)\b/g)
		};
	};
	const pages = (locale) => [content.home(locale), ...content.topics(locale)];
	const reference = new Map(pages('en-us').map((doc) => [doc.peerId, facts(doc)]));
	assert.ok([...reference.values()].some(({ blocks, links }) => blocks.length && links.length));
	for (const locale of i18n.LOCALES) {
		for (const doc of pages(locale)) {
			assert.deepEqual(facts(doc), reference.get(doc.peerId), doc.href);
		}
	}
});

test('the locale picker navigates only when the locale changes', () => {
	const { localeTarget, localeFromPath } = i18n;
	const peers = { 'cy-gb': '/locales/cy-gb/penodau/' };
	assert.equal(localeTarget('en-us', 'en-us', peers), undefined);
	assert.equal(localeTarget('cy-gb', 'cy-gb', peers), undefined);
	assert.equal(localeTarget('cy-gb', 'en-us', peers), '/locales/cy-gb/penodau/');
	assert.equal(localeTarget('zh-cn', 'en-us', peers), '/locales/zh-cn/');
	assert.equal(localeFromPath('/locales/cy-gb/penodau/'), 'cy-gb');
	assert.equal(localeFromPath('/locales/xx/'), undefined);
	assert.equal(localeFromPath('/chapters'), undefined);
});

test('each page has one canonical URL and its alternates', () => {
	const { canonicalUrl, alternates, sitemap } = seo;
	const origin = 'https://opcs-rust.github.io';
	assert.equal(canonicalUrl('/'), `${origin}/`);
	assert.equal(canonicalUrl('/locales/en-us/'), `${origin}/`);
	assert.equal(canonicalUrl('/locales/en-us/chapters/'), `${origin}/chapters`);
	assert.equal(canonicalUrl('/locales/en-gb/chapters/'), `${origin}/locales/en-gb/chapters/`);
	const links = alternates(content.peers(content.home('en-us').peerId));
	assert.equal(links.length, i18n.LOCALES.length + 1);
	assert.deepEqual(links.at(-1), { hreflang: 'x-default', href: `${origin}/` });
	assert.deepEqual(alternates({}), []);
	const xml = sitemap(['/', '/chapters', ...i18n.LOCALES.flatMap((l) => content.localeUrls(l))]);
	assert.equal(xml.match(/<loc>/g).length, 22);
	assert.doesNotMatch(xml, /en-us/);
});

test('every locale has all the interface text', () => {
	const keys = Object.keys(i18n.ui('en-us'));
	for (const locale of i18n.LOCALES) {
		const t = i18n.ui(locale);
		assert.deepEqual(Object.keys(t).sort(), [...keys].sort(), locale);
		assert.ok(Object.values(t).every(Boolean), locale);
		assert.deepEqual(Object.keys(t.themeLabels).sort(), ['dark', 'light'], locale);
		assert.deepEqual(Object.keys(t.sizeLabels).sort(), ['large', 'medium', 'small', 'x-large'], locale);
		for (const choices of [t.themeLabels, t.sizeLabels]) {
			assert.ok(Object.values(choices).every((choice) => choice.trim()), locale);
		}
	}
});
