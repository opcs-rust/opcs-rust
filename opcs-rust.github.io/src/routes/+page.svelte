<script lang="ts">
	import {
		Hero,
		HeroHeadline,
		ActionLink,
		Card,
		Tag,
		TagGroup,
		Alert,
		DataTable,
		DataTableHead,
		DataTableBody,
		DataTableRow,
		DataTableTH,
		DataTableTD
	} from '@lilydesignsystem/svelte-headless';
	import { page } from '$app/state';
	import { crates } from '#lib/crates.js';
	import { homeJsonLd, jsonLdScript } from '#lib/schema.js';
	import Translations from '#lib/Translations.svelte';

	const gh = 'https://github.com/opcs-rust/opcs-rust';

	const quickStart = `use opcs::{check_sequence_str, Chapter, Code, Rule};

// Parse and place a code; O29 is an overflow category of Chapter W.
let code: Code = "O29.1".parse()?;
assert_eq!(code.chapter(), Some(Chapter::W));

// Check an episode's codes against the NCCS sequencing rules.
let findings = check_sequence_str(&["Z94.2", "M10.4"]).map_err(|(_, e)| e)?;
assert_eq!(findings[0].rule, Rule::SubsidiaryInPrimaryPosition); // PRule 7
println!("{}", findings[0]);
// error: Z94.2 (position 1): Chapter Y and Z codes must only be coded
// in a secondary position [PRule7]`;

	const rules = [
		['PRule 7', 'Chapter Y and Z codes only ever in a secondary position'],
		[
			'PGCS14',
			'A Chapter Y code precedes the Chapter Z codes of the same procedure, unless it is a harvest or biopsy code'
		],
		['PGCS16', 'A “conversion from” code (.0) never comes first'],
		['PRule 5', 'Only the principal category may use .8 or .9'],
		['PRule 6', 'Retired codes and categories must not be used'],
		['Appendix 1', 'Paused mesh procedures are flagged for confirmation'],
		['PCSZ2', 'No Z94 laterality in addition to Chapter K (Heart) procedures']
	];
</script>

<svelte:head>
	<title>{page.data.title}</title>
	{@html jsonLdScript(homeJsonLd())}
</svelte:head>

<main id="content">
	<Hero>
		<div class="container">
			<HeroHeadline label="opcs">
				{#snippet media()}
					<TagGroup label="Project tags">
						<Tag label="Language">Rust</Tag>
						<Tag label="Domain">NHS clinical coding</Tag>
						<Tag label="Dependencies">Zero dependencies</Tag>
					</TagGroup>
				{/snippet}
				<h1>OPCS-4 for Rust</h1>
				<p>
					OPCS-4, the OPCS Classification of Interventions and Procedures, is the UK clinical
					coding standard used across the NHS to record operations, procedures, and interventions
					for hospital reporting, service planning, and funding. The <code>opcs</code> crate parses
					and validates OPCS-4 codes, places them in their chapters, and checks coded sequences
					against the National Clinical Coding Standards.
				</p>
				<Translations />
				<div class="cta-row">
					<ActionLink href={gh}>View on GitHub</ActionLink>
					<ActionLink class="secondary" href="/chapters">Browse the chapters</ActionLink>
				</div>
			</HeroHeadline>
		</div>
	</Hero>

	<section aria-labelledby="content-note-heading">
		<div class="container">
			<h2 id="content-note-heading" class="visually-hidden">Content note</h2>
			<Alert type="info" heading="Code only">
				<p>
					This project ships <strong>no OPCS-4 classification content</strong>. The Tabular List
					and code titles are published by NHS England; download a release from TRUD under its
					own terms and load it with <code>Classification::from_reader</code>.
				</p>
			</Alert>
		</div>
	</section>

	<section aria-labelledby="features-heading">
		<div class="container">
			<h2 id="features-heading">Features</h2>
			<div class="card-grid">
				<Card heading="Codes" headingLevel={3}>
					<p>
						Parse <code>H22.9</code>, <code>H229</code>, and categories like <code>H22</code>, with typed
						errors. Read <code>.8</code> (other specified) and <code>.9</code> (unspecified).
					</p>
				</Card>
				<Card heading="Chapters" headingLevel={3} href="/chapters">
					<p>
						All 24 chapters, their published ranges, and which chapter owns each overflow
						<code>O</code> category.
					</p>
				</Card>
				<Card heading="Standards" headingLevel={3}>
					<p>All 171 identifiers in the NCCS OPCS-4 (2026) Index of Standards, for citation.</p>
				</Card>
			</div>

			<h3>Sequencing checks</h3>
			<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
			<div class="table-scroll" role="region" aria-label="Rules checked by check_sequence" tabindex="0">
				<DataTable label="Rules checked by check_sequence">
					<DataTableHead>
						<DataTableRow>
							<DataTableTH scope="col">Standard</DataTableTH>
							<DataTableTH scope="col">Check</DataTableTH>
						</DataTableRow>
					</DataTableHead>
					<DataTableBody>
						{#each rules as [id, text] (id)}
							<DataTableRow>
								<DataTableTD><code>{id}</code></DataTableTD>
								<DataTableTD>{text}</DataTableTD>
							</DataTableRow>
						{/each}
					</DataTableBody>
				</DataTable>
			</div>
		</div>
	</section>

	<section aria-labelledby="quick-start-heading">
		<div class="container">
			<h2 id="quick-start-heading">Quick start</h2>
			<p>Version 0.6.0 targets OPCS-4.11. Version 0.1.0 targets OPCS-4.10.</p>
			<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
			<pre tabindex="0"><code>cargo add opcs</code></pre>
			<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
			<pre tabindex="0"><code>{quickStart}</code></pre>
		</div>
	</section>

	<section aria-labelledby="install-heading">
		<div class="container">
			<h2 id="install-heading">Install the command line</h2>
			<p>
				Install the <code>opcs</code> command with a package manager, or download it from the
				<a href={`${gh}/releases`} rel="external">releases page</a>.
			</p>
			<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
			<pre tabindex="0"><code>brew install opcs-rust/tap/opcs   # macOS and Linux
winget install opcs               # Windows
cargo install opcs-cli            # any platform, with Rust</code></pre>
			<p>
				On Debian or Ubuntu (amd64 and arm64), install from the
				<a href="https://github.com/opcs-rust/apt" rel="external">apt repository</a>:
			</p>
			<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
			<pre tabindex="0"><code>(
  set -e
  key=$(mktemp)
  trap 'rm -f "$key"' EXIT
  curl -fsSL https://opcs-rust.github.io/apt/opcs-archive-keyring.gpg -o "$key"
  echo "1aca580c99dd89b45fde9fb3adbd85852506b1c8d70f0cb80db3a5a684e9eca3  $key" | sha256sum -c -
  sudo install -m 0644 "$key" /usr/share/keyrings/opcs-archive-keyring.gpg
  echo "deb [signed-by=/usr/share/keyrings/opcs-archive-keyring.gpg] https://opcs-rust.github.io/apt stable main" |
    sudo tee /etc/apt/sources.list.d/opcs.list
  sudo apt update
  sudo apt install opcs
)</code></pre>
			<p>
				The winget package is
				<a href="https://github.com/microsoft/winget-pkgs/pull/515228" rel="external">awaiting Microsoft's review</a>. Until it is accepted,
				use the Windows archive from the releases page.
			</p>
		</div>
	</section>

	<section aria-labelledby="fake-heading">
		<div class="container">
			<h2 id="fake-heading">Fake data and the command line</h2>
			<p>
				The <code>opcs</code> crate re-exports its logic from <code>opcs-core</code>. The
				<code>fake</code> feature adds synthetic episodes for tests and demonstrations; their codes
				may not exist in any release. The <code>opcs</code> command comes from <code>opcs-cli</code>.
			</p>
			<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
			<pre tabindex="0"><code>cargo add opcs --features fake
opcs fake --count 3 --seed 42</code></pre>
		</div>
	</section>

	<section aria-labelledby="crates-heading">
		<div class="container">
			<h2 id="crates-heading">Workspace</h2>
			<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
			<div class="table-scroll" role="region" aria-label="Crates in the opcs-rust workspace" tabindex="0">
				<DataTable label="Crates in the opcs-rust workspace">
					<DataTableHead>
						<DataTableRow>
							<DataTableTH scope="col">Crate</DataTableTH>
							<DataTableTH scope="col">Purpose</DataTableTH>
						</DataTableRow>
					</DataTableHead>
					<DataTableBody>
						{#each crates as crate (crate.name)}
							<DataTableRow>
								<DataTableTD>
									<a href={`${gh}/tree/main/${crate.path}`}><code>{crate.name}</code></a>
								</DataTableTD>
								<DataTableTD>{crate.purpose}</DataTableTD>
							</DataTableRow>
						{/each}
					</DataTableBody>
				</DataTable>
			</div>
			<div class="card-grid">
				<Card heading="Read the spec" headingLevel={3} href={`${gh}/blob/main/spec/README.md`}>
					<p>The project's distillation of the National Clinical Coding Standards OPCS-4 (2026).</p>
				</Card>
				<Card heading="Source standard" headingLevel={3} href="https://classbrowser.nhs.uk/ref_books/OPCS-4.11_NCCS-2026.pdf">
					<p>National Clinical Coding Standards OPCS-4 (2026), NHS England (PDF).</p>
				</Card>
			</div>
		</div>
	</section>
</main>

<style>
	.visually-hidden {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip: rect(0 0 0 0);
		white-space: nowrap;
	}
</style>
