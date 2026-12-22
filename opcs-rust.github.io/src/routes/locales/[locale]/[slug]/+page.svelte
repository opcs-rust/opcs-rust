<script lang="ts">
	import { page } from '$app/state';
	import { ui } from '#lib/i18n.js';
	import { chapterRows, chaptersJsonLd, jsonLdScript } from '#lib/schema.js';

	let { data } = $props();
	const t = $derived(ui(data.locale));
</script>

<svelte:head>
	<title>{page.data.title}</title>
	<meta name="description" content={data.doc.title} />
	{@html jsonLdScript(
		chaptersJsonLd({
			locale: data.locale,
			path: data.doc.href,
			title: page.data.title,
			homeHref: data.homeHref,
			rows: chapterRows(data.doc.body)
		})
	)}
</svelte:head>

<main id="content">
	<div class="container prose">
		<nav aria-label={t.breadcrumb} class="breadcrumb">
			<ol>
				<li><a href={data.homeHref}>{t.home}</a></li>
				<li aria-current="page">{data.doc.title}</li>
			</ol>
		</nav>
		<h1>{data.doc.title}</h1>
		<p class="subheadline">{@html data.doc.subheadline}</p>
		{@html data.doc.body}
	</div>
</main>
