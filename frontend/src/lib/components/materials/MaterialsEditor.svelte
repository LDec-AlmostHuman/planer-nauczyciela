<script lang="ts">
	import { untrack } from 'svelte';
	import { api } from '#lib/api.ts';
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import { fromMaterialsDraft, REQ_LEVELS, toMaterialsDraft } from '#lib/materials.ts';
	import type { MaterialsItem } from '#lib/types.ts';
	import GradedRows from './GradedRows.svelte';
	import PairRows from './PairRows.svelte';

	let {
		programmeId,
		item,
		onsave,
		oncancel,
		onfail
	}: {
		programmeId: string;
		item: MaterialsItem;
		onsave: (m: MaterialsItem) => void;
		oncancel: () => void;
		onfail: (e: unknown) => void;
	} = $props();

	// Private copy of the unit materials while editing.
	const start = untrack(() => item);
	let draft = $state(toMaterialsDraft(start.content));
	let busy = $state(false);

	const id = $derived(`materials-${item.unit_index}`);
	const reqKey = (lv: string) => `materials.req_${lv}` as TKey;

	async function save(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		try {
			const updated = await api<MaterialsItem>('PUT', `/api/programmes/${programmeId}/materials/${item.unit_index}`, {
				content: fromMaterialsDraft(draft)
			});
			onsave(updated);
		} catch (err) {
			onfail(err);
		} finally {
			busy = false;
		}
	}
</script>

<form onsubmit={save}>
	<h3>{t('materials.studentPart')}</h3>
	<div class="field">
		<label for="{id}-sum">{t('materials.summary')}</label>
		<textarea id="{id}-sum" bind:value={draft.summary} required></textarea>
	</div>
	<h4>{t('materials.keyTerms')}</h4>
	<PairRows bind:rows={draft.terms} id="{id}-terms" labelA="materials.term" labelB="materials.definition" addLabel="materials.addTerm" />
	<h4>{t('materials.exercises')}</h4>
	<PairRows bind:rows={draft.exercises} id="{id}-ex" labelA="materials.question" labelB="materials.answer" addLabel="materials.addExercise" />

	<h3>{t('materials.requirements')}</h3>
	<p class="muted">{t('materials.reqHint')}</p>
	{#each REQ_LEVELS as lv (lv)}
		<div class="field">
			<label for="{id}-req-{lv}">{t(reqKey(lv))}</label>
			<textarea id="{id}-req-{lv}" bind:value={draft.requirements[lv]}></textarea>
		</div>
	{/each}

	<h3>{t('materials.support')}</h3>
	<div class="field">
		<label for="{id}-expl">{t('materials.explanation')}</label>
		<textarea id="{id}-expl" bind:value={draft.explanation}></textarea>
	</div>
	<div class="field">
		<label for="{id}-ex2">{t('materials.workedExample')}</label>
		<textarea id="{id}-ex2" bind:value={draft.worked_example}></textarea>
	</div>
	<h4>{t('materials.diagnostic')}</h4>
	<PairRows bind:rows={draft.diagnostic} id="{id}-diag" labelA="materials.question" labelB="materials.answer" addLabel="materials.addQuestion" />
	<h4>{t('materials.supportExercises')}</h4>
	<GradedRows bind:rows={draft.graded} id="{id}-graded" />
	<div class="field">
		<label for="{id}-catch">{t('materials.catchUp')}</label>
		<textarea id="{id}-catch" bind:value={draft.catch_up}></textarea>
	</div>

	<div class="actions">
		<button type="submit" class="btn" disabled={busy || !draft.summary.trim()}>{t('materials.save')}</button>
		<button type="button" class="btn secondary" onclick={oncancel} disabled={busy}>{t('common.cancel')}</button>
	</div>
</form>

<style>
	h3 { font-size: 1rem; margin: 1.25rem 0 0.5rem; }
	h4 { font-size: 0.95rem; font-weight: 500; margin: 0.75rem 0 0.35rem; }
	.actions { display: flex; gap: 0.75rem; flex-wrap: wrap; }
</style>
