<script lang="ts">
	import { Hero, HeroHeadline, ActionLink, Tag, TagGroup } from '@lilydesignsystem/svelte-headless';
	import { page } from '$app/state';
	import { ui } from '#lib/i18n.js';
	import { homeJsonLd, jsonLdScript } from '#lib/schema.js';
	import Translations from '#lib/Translations.svelte';

	let { data } = $props();
	const t = $derived(ui(data.locale));
</script>

<svelte:head>
	<title>{page.data.title}</title>
	<meta name="description" content={data.doc.title} />
	{@html jsonLdScript(homeJsonLd(data.locale))}
</svelte:head>

<main id="content">
	<Hero>
		<div class="container">
			<HeroHeadline label={data.doc.title}>
				{#snippet media()}
					<TagGroup label={t.projectTags}>
						<Tag label="Rust">Rust</Tag>
						<Tag label="OPCS-4">OPCS-4</Tag>
						<Tag label="NHS">NHS</Tag>
					</TagGroup>
				{/snippet}
				<h1>{data.doc.title}</h1>
				<p class="subheadline">{@html data.doc.subheadline}</p>
				<p>{@html data.doc.intro}</p>
				<Translations locale={data.locale} />
				<div class="cta-row">
					<ActionLink href="https://github.com/opcs-rust/opcs-rust">{t.viewOnGitHub}</ActionLink>
					<ActionLink class="secondary" href={data.chaptersHref}>{t.browseChapters}</ActionLink>
				</div>
			</HeroHeadline>
		</div>
	</Hero>

	<div class="container prose">
		{@html data.doc.body}
	</div>
</main>
