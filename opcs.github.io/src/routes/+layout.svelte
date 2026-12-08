<script lang="ts">
	import favicon from '#lib/assets/favicon.svg';
	import '#lib/theme.css';
	import { SkipLink, Header, Footer, NavigationMenu } from '@lilydesignsystem/svelte-headless';
	import { ThemePicker } from '@lilydesignsystem/svelte-theme-picker';
	import { TextSizePicker } from '@lilydesignsystem/svelte-text-size-picker';
	import { SharePicker } from '@lilydesignsystem/svelte-share-picker';
	import { page } from '$app/state';
	import { shareTargets } from '#lib/share-targets.js';

	let { children } = $props();

	const year = new Date().getFullYear();
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
</svelte:head>

<SkipLink href="#content" label="Skip to content" />

<Header label="Site header">
	<div class="container">
		<a class="brand" href="/">
			opcs <small>OPCS-4 for Rust</small>
		</a>
		<div class="header-right">
			<NavigationMenu label="Primary">
				<a href="/#features-heading">Features</a>
				<a href="/#quick-start-heading">Quick start</a>
				<a href="/chapters">Chapters</a>
				<a href="https://github.com/opcs-rust/opcs-rust">GitHub</a>
			</NavigationMenu>
			<div class="header-utilities">
				<ThemePicker
					label="Color theme"
					themesUrl="/themes"
					themes={['light', 'dark']}
					detectFromSystem
					storageKey="opcs-theme"
				/>
				<TextSizePicker
					label="Text size"
					sizes={['small', 'medium', 'large', 'x-large']}
					storageKey="opcs-text-size"
				/>
				<SharePicker
					label="Share this page"
					url={page.url.href}
					title={page.data.title}
					targets={shareTargets}
					copyLabel="Copy link"
					copiedLabel="Link copied"
					copyFailedLabel="Couldn't copy link"
				/>
			</div>
		</div>
	</div>
</Header>

{@render children()}

<Footer label="Site footer">
	<div class="container">
		<p>
			© {year}
			<a href="https://github.com/opcs-rust/opcs-rust">opcs-rust</a>
			· Code licensed
			<a href="https://github.com/opcs-rust/opcs-rust/blob/main/opcs.github.io/LICENSE">Apache-2.0</a>
			· Built with
			<a href="https://svelte.dev">SvelteKit</a>
			and the
			<a href="https://lilydesignsystem.github.io/">Lily Design System</a>
		</p>
		<p>
			OPCS-4 is maintained by NHS England. This project is an independent work: it is not
			affiliated with, endorsed by, or certified by NHS England, and it ships no OPCS-4
			classification content.
		</p>
	</div>
</Footer>
