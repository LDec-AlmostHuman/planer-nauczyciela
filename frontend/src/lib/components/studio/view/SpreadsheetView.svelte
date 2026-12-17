<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { SpreadsheetContent } from '#lib/studio-types.ts';

	/** Phase 21 (the pilot teacher: "Arkusz kalkulacyjny"): the tasks and each sheet as a grid with column
	 * letters and row numbers; formula cells are marked (empty and yellow in the pupils' file). */
	let { content }: { content: SpreadsheetContent } = $props();

	/** Column letter: 0 -> A, 25 -> Z, 26 -> AA. */
	function column(i: number): string {
		let s = '';
		for (let n = i + 1; n > 0; n = Math.floor((n - 1) / 26)) s = String.fromCharCode(65 + ((n - 1) % 26)) + s;
		return s;
	}
	const width = (rows: string[][]) => Math.max(0, ...rows.map((r) => r.length));
	const formula = (v: string | undefined) => !!v && v.trim().startsWith('=');
</script>

<h4 class="title">{content.title}</h4>
{#if content.tasks.length}
	<ol class="tasks">
		{#each content.tasks as task, i (i)}<li>{task}</li>{/each}
	</ol>
{/if}
<p class="muted hint">{t('studio.sheetFormulaHint')}</p>
{#each content.sheets as sh, si (si)}
	<section>
		<h4>{sh.name}</h4>
		<div class="wrap">
			<table>
				<thead>
					<tr>
						<th></th>
						{#each Array.from({ length: width(sh.rows) }, (_, i) => i) as c (c)}<th scope="col">{column(c)}</th>{/each}
					</tr>
				</thead>
				<tbody>
					{#each sh.rows as row, ri (ri)}
						<tr>
							<th scope="row">{ri + 1}</th>
							{#each Array.from({ length: width(sh.rows) }, (_, i) => i) as c (c)}
								<td class:formula={formula(row[c])} class:head={ri === 0}>{row[c] ?? ''}</td>
							{/each}
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	</section>
{/each}

<style>
	.title { font-size: 1.05rem; margin: 0 0 0.5rem; }
	.tasks { margin: 0 0 0.5rem; padding-left: 1.25rem; display: grid; gap: 0.25rem; }
	.hint { font-size: 0.85rem; margin: 0 0 0.5rem; }
	h4 { font-size: 0.95rem; margin: 0.75rem 0 0.35rem; }
	.wrap { overflow-x: auto; }
	table { border-collapse: collapse; font-size: 0.85rem; }
	th, td { border: 1px solid var(--border); padding: 0.2rem 0.5rem; text-align: left; white-space: nowrap; }
	th { background: var(--bg); color: var(--muted); font-weight: 500; }
	td.head { font-weight: 600; }
	/* The yellow of the pupils' file, in the page's light and dark colours. */
	td.formula { background: var(--warn-bg); border-color: var(--warn-border); font-family: ui-monospace, monospace; }
</style>
