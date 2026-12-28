// A small markdown renderer for this site's own content files
// (locales/<code>/**/index.md). It supports exactly what those files use:
// ## and ### headings, paragraphs, "- " lists, pipe tables, fenced code,
// and inline code, **bold**, and [links](url). Everything is HTML-escaped.

const escapeHtml = (s: string): string =>
	s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

/** Render inline markdown: `code`, **bold**, [text](url). */
export function renderInline(text: string): string {
	return text
		.split(/(`[^`]*`)/)
		.map((part) => {
			if (part.startsWith('`') && part.endsWith('`') && part.length >= 2) {
				return `<code>${escapeHtml(part.slice(1, -1))}</code>`;
			}
			return escapeHtml(part)
				.replace(/\*\*(.+?)\*\*/g, '<strong>$1</strong>')
				.replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, (_m, label: string, href: string) => {
					const external = /^https?:/.test(href);
					return `<a href="${href}"${external ? ' rel="external"' : ''}>${label}</a>`;
				});
		})
		.join('');
}

/** Inline markdown as plain text, for places that take no markup. */
export const plainText = (text: string): string =>
	text
		.replace(/\s+/g, ' ')
		.replace(/\[([^\]]+)\]\([^)\s]+\)/g, '$1')
		.replace(/\*\*(.+?)\*\*/g, '$1')
		.replace(/`([^`]*)`/g, '$1');

const cells = (row: string): string[] =>
	row
		.trim()
		.replace(/^\|/, '')
		.replace(/\|$/, '')
		.split('|')
		.map((c) => c.trim());

/**
 * Render block markdown to HTML. Code blocks and tables can scroll sideways, so
 * they take keyboard focus; a table's region is named by its column headings.
 */
export function renderMarkdown(md: string): string {
	const lines = md.replace(/\r\n/g, '\n').split('\n');
	const out: string[] = [];
	let i = 0;
	while (i < lines.length) {
		const line = lines[i];
		if (line.trim() === '') {
			i++;
		} else if (line.startsWith('```')) {
			const lang = line.slice(3).trim();
			const body: string[] = [];
			i++;
			while (i < lines.length && !lines[i].startsWith('```')) body.push(lines[i++]);
			i++;
			const cls = lang ? ` class="language-${escapeHtml(lang)}"` : '';
			out.push(`<pre dir="ltr" tabindex="0"><code${cls}>${escapeHtml(body.join('\n'))}</code></pre>`);
		} else if (/^#{2,3} /.test(line)) {
			const level = line.startsWith('### ') ? 3 : 2;
			out.push(`<h${level}>${renderInline(line.slice(level + 1).trim())}</h${level}>`);
			i++;
		} else if (line.startsWith('- ')) {
			const items: string[] = [];
			while (i < lines.length && lines[i].startsWith('- ')) items.push(lines[i++].slice(2));
			out.push(`<ul>${items.map((t) => `<li>${renderInline(t)}</li>`).join('')}</ul>`);
		} else if (line.startsWith('|')) {
			const rows: string[] = [];
			while (i < lines.length && lines[i].startsWith('|')) rows.push(lines[i++]);
			const [head, , ...body] = rows;
			const label = escapeHtml(plainText(cells(head).join(', ')));
			const th = cells(head).map((c) => `<th scope="col">${renderInline(c)}</th>`).join('');
			const tb = body
				.map((r) => {
					const [key, ...values] = cells(r);
					const data = values.map((c) => `<td>${renderInline(c)}</td>`).join('');
					return `<tr><th scope="row">${renderInline(key)}</th>${data}</tr>`;
				})
				.join('');
			out.push(`<div class="table-scroll" role="region" aria-label="${label}" tabindex="0"><table><thead><tr>${th}</tr></thead><tbody>${tb}</tbody></table></div>`);
		} else {
			const para: string[] = [];
			while (i < lines.length && lines[i].trim() !== '' && !/^(#{1,3} |- |\||```)/.test(lines[i])) {
				para.push(lines[i++].trim());
			}
			if (para.length === 0) {
				// A stray "# " heading inside a body: render as h2 rather than loop.
				out.push(`<h2>${renderInline(lines[i++].replace(/^#+ /, ''))}</h2>`);
			} else {
				out.push(`<p>${renderInline(para.join(' '))}</p>`);
			}
		}
	}
	return out.join('\n');
}
