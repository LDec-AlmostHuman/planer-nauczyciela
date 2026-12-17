<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { SUPPORT_LEVELS } from '#lib/materials.ts';
	import type { SupportExercise } from '#lib/types.ts';

	/** Repeatable rows of graded support exercises: level, question, hint and answer. */
	let { rows = $bindable(), id }: { rows: SupportExercise[]; id: string } = $props();

	function add() {
		rows.push({ question: '', hint: '', answer: '', level: 1 });
	}

	function remove(row: SupportExercise) {
		rows = rows.filter((r) => r !== row);
	}
</script>

{#each rows as row, i (row)}
	<div class="graded">
		<div class="row">
			<div class="field level">
				<label for="{id}-{i}-lv">{t('materials.levelLabel')}</label>
				<select id="{id}-{i}-lv" bind:value={row.level}>
					{#each SUPPORT_LEVELS as n (n)}
						<option value={n}>{t('materials.level', { n })}</option>
					{/each}
				</select>
			</div>
			<div class="field">
				<label for="{id}-{i}-q">{t('materials.question')}</label>
				<input id="{id}-{i}-q" bind:value={row.question} />
			</div>
		</div>
		<div class="row">
			<div class="field">
				<label for="{id}-{i}-h">{t('materials.hint')}</label>
				<input id="{id}-{i}-h" bind:value={row.hint} />
			</div>
			<div class="field">
				<label for="{id}-{i}-a">{t('materials.answer')}</label>
				<input id="{id}-{i}-a" bind:value={row.answer} />
			</div>
			<button type="button" class="btn secondary" onclick={() => remove(row)}>{t('materials.remove')}</button>
		</div>
	</div>
{/each}
<button type="button" class="btn secondary add" onclick={add}>{t('materials.addExercise')}</button>

<style>
	.graded { border-bottom: 1px solid var(--border); margin-bottom: 0.9rem; }
	.row { display: flex; gap: 0 0.75rem; flex-wrap: wrap; align-items: flex-end; }
	.row .field { flex: 1 1 200px; }
	.row .level { flex: 0 1 160px; }
	.row .btn { margin-bottom: 0.9rem; }
	.add { margin-bottom: 0.9rem; }
</style>
