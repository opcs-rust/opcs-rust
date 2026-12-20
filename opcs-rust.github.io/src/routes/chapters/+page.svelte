<script lang="ts">
	import {
		DataTable,
		DataTableHead,
		DataTableBody,
		DataTableRow,
		DataTableTH,
		DataTableTD
	} from '@lilydesignsystem/svelte-headless';
	import { page } from '$app/state';
	import { chapters } from '#lib/chapters.js';
	import { chaptersJsonLd, jsonLdScript } from '#lib/schema.js';
</script>

<svelte:head>
	<title>{page.data.title}</title>
	<meta name="description" content="The 24 chapters of OPCS-4 with their published category ranges and overflow categories." />
	{@html jsonLdScript(chaptersJsonLd({ path: '/chapters', title: page.data.title, homeHref: '/' }))}
</svelte:head>

<main id="content">
	<section aria-labelledby="chapters-heading">
		<div class="container">
			<h1 id="chapters-heading">OPCS-4 chapters</h1>
			<p>
				OPCS-4 has 24 chapters: 20 body-system chapters (A–T and V–W), Chapter U for diagnostic
				imaging, testing and rehabilitation, Chapter X for miscellaneous operations, and two
				subsidiary chapters — Y (methods of operation) and Z (sites and laterality) — whose codes
				are only ever coded in a secondary position. When a chapter is full, overflow categories
				use the letter <code>O</code> whatever chapter they belong to.
			</p>
			<p>Ranges come from the National Clinical Coding Standards OPCS-4 (2026) and the OPCS-4.11 Tabular List (F and N).</p>
			<div class="table-scroll">
				<DataTable label="OPCS-4 chapters">
					<DataTableHead>
						<DataTableRow>
							<DataTableTH scope="col">Chapter</DataTableTH>
							<DataTableTH scope="col">Title</DataTableTH>
							<DataTableTH scope="col">Categories</DataTableTH>
						</DataTableRow>
					</DataTableHead>
					<DataTableBody>
						{#each chapters as ch (ch.letter)}
							<DataTableRow>
								<DataTableTD><code>{ch.letter}</code></DataTableTD>
								<DataTableTD>{ch.title}</DataTableTD>
								<DataTableTD>{ch.ranges}</DataTableTD>
							</DataTableRow>
						{/each}
					</DataTableBody>
				</DataTable>
			</div>
		</div>
	</section>
</main>
