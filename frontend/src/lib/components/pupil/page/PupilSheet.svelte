<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { pupilCells } from '#lib/pupil-page.ts';
	import type { SpreadsheetContent } from '#lib/studio-types.ts';

	/** Phase 22 (D2): the spreadsheet as the pupils' XLSX - the formulas left for them to write. */
	let { content }: { content: SpreadsheetContent } = $props();
	const formula = (c: string) => c.trim().startsWith('=');
	const hasFormulas = $derived(content.sheets.some((s) => s.rows.some((r) => r.some(formula))));
</script>

{#if content.title}<h3>{content.title}</h3>{/if}
{#if content.tasks.length}
	<div class="pp-block">
		<h4>{t('pupilPage.sheetTasks')}</h4>
		<ol>
			{#each content.tasks as task, i (i)}<li class="pp-text">{task}</li>{/each}
		</ol>
	</div>
{/if}
{#each content.sheets as s, i (i)}
	<div class="pp-block">
		<h4>{s.name}</h4>
		<div class="pp-table-wrap">
			<table>
				{#if s.rows.length}
					<thead>
						<tr>{#each s.rows[0] as h, j (j)}<th scope="col">{h}</th>{/each}</tr>
					</thead>
				{/if}
				<tbody>
					{#each s.rows.slice(1) as r, j (j)}
						{@const cells = pupilCells(r)}
						<tr>
							{#each r as cell, k (k)}<td class={formula(cell) ? 'pp-fill' : undefined}>{cells[k]}</td>{/each}
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	</div>
{/each}
{#if hasFormulas}<p class="pp-muted">{t('pupilPage.sheetFill')}</p>{/if}
