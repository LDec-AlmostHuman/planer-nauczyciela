<script lang="ts">
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import { MILESTONE_KINDS, type UnitDraft } from '#lib/programme.ts';

	let { draft = $bindable() }: { draft: UnitDraft } = $props();

	const id = $derived(`unit-${draft.unit.index}`);
	const msKey = (k: string) => `programme.ms_${k}` as TKey;
</script>

<fieldset class="card">
	<legend>
		<strong>{t('programme.unit', { i: draft.unit.index })}</strong>
		<span class="muted">{t('programme.unitRange', { from: draft.unit.from_seq, to: draft.unit.to_seq })}</span>
	</legend>
	<div class="row">
		<div class="field">
			<label for="{id}-title">{t('programme.unitTitle')}</label>
			<input id="{id}-title" bind:value={draft.title} maxlength="200" />
		</div>
		<div class="field">
			<label for="{id}-lessons">{t('programme.unitLessons')}</label>
			<input id="{id}-lessons" type="number" min="1" step="1" bind:value={draft.lessons} />
		</div>
	</div>
	<div class="field">
		<label for="{id}-goals">{t('programme.unitGoals')}</label>
		<textarea id="{id}-goals" bind:value={draft.goals}></textarea>
	</div>
	<div class="row">
		<div class="field">
			<label for="{id}-ms">{t('programme.milestone')}</label>
			<select id="{id}-ms" bind:value={draft.kind}>
				<option value="none">{t('programme.ms_none')}</option>
				{#each MILESTONE_KINDS as k (k)}
					<option value={k}>{t(msKey(k))}</option>
				{/each}
			</select>
		</div>
		{#if draft.kind !== 'none'}
			<div class="field">
				<label for="{id}-mst">{t('programme.milestoneTitle')}</label>
				<input id="{id}-mst" bind:value={draft.msTitle} maxlength="200" />
			</div>
		{/if}
	</div>
</fieldset>

<style>
	fieldset { margin: 0; min-width: 0; }
	legend { display: flex; gap: 0.5rem; align-items: baseline; padding: 0 0.25rem; }
	.row { display: grid; grid-template-columns: repeat(auto-fit, minmax(160px, 1fr)); gap: 0 0.75rem; }
</style>
