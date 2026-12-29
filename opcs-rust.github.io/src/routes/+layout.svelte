<script lang="ts">
	import favicon from '#lib/assets/favicon.svg';
	import '#lib/theme.css';
	import { SkipLink, Header, Footer, NavigationMenu } from '@lilydesignsystem/svelte-headless';
	import { ThemePicker } from '@lilydesignsystem/svelte-theme-picker';
	import { TextSizePicker } from '@lilydesignsystem/svelte-text-size-picker';
	import { SharePicker } from '@lilydesignsystem/svelte-share-picker';
	import { LocalePicker } from '@lilydesignsystem/svelte-locale-picker';
	import { goto } from '$app/navigation';
	import {
		DEFAULT_LOCALE,
		LOCALES,
		LOCALE_LABELS,
		bcp47,
		localeFromPath,
		localeTarget,
		ui
	} from '#lib/i18n.js';
	import { alternates, canonicalUrl } from '#lib/seo.js';
	import { page } from '$app/state';
	import { chaptersHref } from '#lib/chapter-links.js';
	import { shareTargets } from '#lib/share-targets.js';

	let { children } = $props();

	const year = new Date().getFullYear();

	// Under /locales/<code>/ the locale layout supplies these; elsewhere the
	// page is the canonical English.
	const locale = $derived(localeFromPath(page.url.pathname));
	const peers = $derived((page.data.peers ?? {}) as Record<string, string>);
	const t = $derived(ui(locale));
	const url = $derived(canonicalUrl(page.url.pathname));
	const homeHref = $derived((page.data.homeHref as string | undefined) ?? (locale ? `/locales/${locale}/` : '/'));

	function switchLocale(next: string) {
		const target = localeTarget(next, locale ?? DEFAULT_LOCALE, peers);
		if (target) goto(target);
	}
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
	{#if page.status === 200}
		<meta name="description" content={page.data.description} />
		<link rel="canonical" href={url} />
		{#each alternates(peers) as alt (alt.hreflang)}
			<link rel="alternate" hreflang={alt.hreflang} href={alt.href} />
		{/each}
		<meta property="og:type" content="website" />
		<meta property="og:site_name" content="opcs" />
		<meta property="og:title" content={page.data.title} />
		<meta property="og:description" content={page.data.description} />
		<meta property="og:url" content={url} />
		<meta property="og:locale" content={bcp47(locale ?? DEFAULT_LOCALE).replace('-', '_')} />
	{/if}
</svelte:head>

<SkipLink href="#content" label={t.skipToContent} />

<Header label={t.siteHeader}>
	<div class="container">
		<a class="brand" href={homeHref}>
			opcs <small>{t.wordmark}</small>
		</a>
		<div class="header-right">
			<NavigationMenu label={t.primaryNav}>
				<a href={homeHref}>{t.home}</a>
				<a href={chaptersHref(locale)}>{t.chapters}</a>
				<a href="https://github.com/opcs-rust/opcs-rust">GitHub</a>
			</NavigationMenu>
			<div class="header-utilities">
				<ThemePicker
					label={t.colorTheme}
					themeLabels={t.themeLabels}
					themesUrl="/themes"
					themes={['light', 'dark']}
					detectFromSystem
					storageKey="opcs-theme"
				/>
				<TextSizePicker
					label={t.textSize}
					sizeLabels={t.sizeLabels}
					sizes={['small', 'medium', 'large', 'x-large']}
					storageKey="opcs-text-size"
				/>
				<LocalePicker
					label={t.language}
					locales={[...LOCALES]}
					value={locale ?? DEFAULT_LOCALE}
					localeLabels={LOCALE_LABELS}
					onChange={switchLocale}
				/>
				<SharePicker
					label={t.sharePage}
					url={page.url.href}
					title={page.data.title}
					targets={shareTargets}
					copyLabel={t.copyLink}
					copiedLabel={t.linkCopied}
					copyFailedLabel={t.copyFailed}
				/>
			</div>
		</div>
	</div>
</Header>

{@render children()}

<Footer label={t.siteFooter}>
	<div class="container">
		<p>
			© {year}
			<a href="https://github.com/opcs-rust/opcs-rust">opcs-rust</a>
			· {t.license}
			<a href="https://github.com/opcs-rust/opcs-rust/blob/main/opcs-rust.github.io/LICENSE">Apache-2.0</a>
			· {t.builtWith}
			<a href="https://svelte.dev">SvelteKit</a>,
			<a href="https://lilydesignsystem.github.io/">Lily Design System</a>
		</p>
		<p>{t.disclaimer}</p>
	</div>
</Footer>
