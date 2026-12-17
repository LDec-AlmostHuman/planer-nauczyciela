<script lang="ts">
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import type { Pair } from '#lib/materials.ts';

	/** Repeatable two-input rows (term + definition, question + answer) with add and remove. */
	let {
		rows = $bindable(),
		id,
		labelA,
		labelB,
		addLabel
	}: { rows: Pair[]; id: string; labelA: TKey; labelB: TKey; addLabel: TKey } = $props();

	function add() {
		rows.push({ a: '', b: '' });
	}

	function remove(row: Pair) {
		rows = rows.filter((r) => r !== row);
	}
</script>

{#each rows as row, i (row)}
	<div class="row">
		<div class="field">
			<label for="{id}-{i}-a">{t(labelA)}</label>
			<input id="{id}-{i}-a" bind:value={row.a} />
		</div>
		<div class="field">
			<label for="{id}-{i}-b">{t(labelB)}</label>
			<input id="{id}-{i}-b" bind:value={row.b} />
		</div>
		<button type="button" class="btn secondary" onclick={() => remove(row)}>{t('materials.remove')}</button>
	</div>
{/each}
<button type="button" class="btn secondary add" onclick={add}>{t(addLabel)}</button>

<style>
	.row { display: flex; gap: 0 0.75rem; flex-wrap: wrap; align-items: flex-end; }
	.row .field { flex: 1 1 200px; }
	.row .btn { margin-bottom: 0.9rem; }
	.add { margin-bottom: 0.9rem; }
</style>
