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
</script>

<svelte:head>
	<title>{page.data.title}</title>
	<meta name="description" content="The 24 chapters of OPCS-4 with their published category ranges and overflow categories." />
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
			<p>Ranges as published in the National Clinical Coding Standards OPCS-4 (2025), for OPCS-4.10.</p>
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
								<DataTableTD>{ch.ranges || 'Not listed in NCCS 2025'}</DataTableTD>
							</DataTableRow>
						{/each}
					</DataTableBody>
				</DataTable>
			</div>
		</div>
	</section>
</main>
