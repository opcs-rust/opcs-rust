<script lang="ts">
	import { translations, ui } from '#lib/i18n.js';

	let { locale }: { locale?: string } = $props();
	const t = $derived(ui(locale));
</script>

<p class="translations">
	{t.translations}
	{#each translations as tr, i (tr.locale)}<a href="/locales/{tr.locale}/" lang={tr.lang} hreflang={tr.lang}
			>{tr.name}</a
		>{i < translations.length - 1 ? t.listSeparator : ''}{/each}
</p>
