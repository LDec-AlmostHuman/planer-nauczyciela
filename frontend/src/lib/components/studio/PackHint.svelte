<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { label, type WizardDraft } from '#lib/studio.ts';
	import { packLacks } from '#lib/studio-asks.ts';

	/**
	 * Phase 27 (the pilot teacher's test 3: "zaznaczyłem zadania, a nie ma ich w materiałach"): the exercise
	 * types only tell the assistant what kind of tasks to plan; the pupils get them in a material.
	 * When the pack has none - or the request names a spreadsheet - it is offered with one click.
	 */
	let { draft = $bindable(), exercises }: { draft: WizardDraft; exercises: boolean } = $props();

	const lacks = $derived(
		packLacks(draft.pack_scope, exercises ? draft.exercise_types : [], [draft.topic, draft.idea, draft.notes].join('\n'))
	);
</script>

{#each lacks as k (k)}
	<div class="notice hint" role="status">
		<span>{t(k === 'spreadsheet' ? 'studio.lacksSpreadsheet' : 'studio.lacksTasks')}</span>
		<button type="button" class="btn secondary" onclick={() => (draft.pack_scope = [...draft.pack_scope, k])}>
			{t('studio.addToPack', { name: label('kind', k) })}
		</button>
	</div>
{/each}

<style>
	.hint { display: flex; flex-wrap: wrap; gap: 0.5rem 1rem; align-items: center; justify-content: space-between; margin-bottom: 0.9rem; }
	.hint span { flex: 1 1 18rem; }
</style>
