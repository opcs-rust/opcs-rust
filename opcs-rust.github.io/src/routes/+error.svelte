<script lang="ts">
	// Also the site's 404.html, which GitHub Pages serves for any unknown path.
	import { page } from '$app/state';
	import { localeFromPath, ui } from '#lib/i18n.js';

	const locale = $derived(localeFromPath(page.url.pathname));
	const t = $derived(ui(locale));
</script>

<svelte:head>
	<title>{t.notFound} — opcs</title>
	<meta name="robots" content="noindex" />
</svelte:head>

<main id="content">
	<div class="container prose">
		<h1>{t.notFound}</h1>
		<p>{t.notFoundText}</p>
		<p><a href={locale ? `/locales/${locale}/` : '/'}>{t.home}</a></p>
	</div>
</main>
