<script lang="ts">
	import favicon from '#lib/assets/favicon.svg';
	import '#lib/theme.css';
	import { SkipLink, Header, Footer, NavigationMenu } from '@lilydesignsystem/svelte-headless';
	import { ThemePicker } from '@lilydesignsystem/svelte-theme-picker';
	import { TextSizePicker } from '@lilydesignsystem/svelte-text-size-picker';
	import { SharePicker } from '@lilydesignsystem/svelte-share-picker';
	import { LocalePicker } from '@lilydesignsystem/svelte-locale-picker';
	import { goto } from '$app/navigation';
	import { DEFAULT_LOCALE, LOCALES, LOCALE_LABELS, ui } from '#lib/i18n.js';
	import { page } from '$app/state';
	import { shareTargets } from '#lib/share-targets.js';

	let { children } = $props();

	const year = new Date().getFullYear();

	// Under /locales/<code>/ the locale layout supplies these; elsewhere the
	// page is the canonical English.
	const locale = $derived(page.data.locale as string | undefined);
	const t = $derived(ui(locale));
	const homeHref = $derived((page.data.homeHref as string | undefined) ?? '/');
	const chaptersHref = $derived(
		(page.data.topicLinks as { href: string }[] | undefined)?.[0]?.href ?? '/chapters'
	);

	// Picking a locale goes to "this page" in that locale, resolved by
	// .locale-peer-id; the locale's home page when there is no peer.
	function switchLocale(next: string) {
		const peers = (page.data.peers ?? {}) as Record<string, string>;
		goto(peers[next] ?? `/locales/${next}/`);
	}
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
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
				<a href={chaptersHref}>{t.chapters}</a>
				<a href="https://github.com/opcs-rust/opcs-rust">GitHub</a>
			</NavigationMenu>
			<div class="header-utilities">
				<ThemePicker
					label={t.colorTheme}
					themesUrl="/themes"
					themes={['light', 'dark']}
					detectFromSystem
					storageKey="opcs-theme"
				/>
				<TextSizePicker
					label={t.textSize}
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
