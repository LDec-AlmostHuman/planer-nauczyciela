<script lang="ts">
	import { onMount } from 'svelte';
	import LocalLinkNotice from '#lib/components/class/LocalLinkNotice.svelte';
	import { features, loadFeatures } from '#lib/features.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { label, START_MODES, type WizardDraft } from '#lib/studio.ts';

	/** How the lesson starts: own idea, several options to choose from, or with the students. */
	let { draft = $bindable() }: { draft: WizardDraft } = $props();

	// Phase 11 (CR-04): "Zaprojektujmy z uczniami" only while the student_input feature is on.
	const modes = $derived(START_MODES.filter((m) => m !== 'with_students' || features.student_input));

	onMount(() => {
		loadFeatures();
	});

	$effect(() => {
		if (features.loaded && !modes.includes(draft.start_mode)) draft.start_mode = 'options';
	});
</script>

<fieldset>
	<legend>{t('studio.startMode')}</legend>
	<div class="modes">
		{#each modes as m (m)}
			<label class="mode" class:chosen={draft.start_mode === m}>
				<input type="radio" name="w-start" value={m} bind:group={draft.start_mode} />
				<strong>{label('start', m)}</strong>
				<span class="muted">{label('startDesc', m)}</span>
			</label>
		{/each}
	</div>
</fieldset>

{#if draft.start_mode === 'own_idea'}
	<div class="field">
		<label for="w-idea">{t('studio.idea')}</label>
		<textarea id="w-idea" bind:value={draft.idea} maxlength="2000" placeholder={t('studio.ideaPlaceholder')}></textarea>
	</div>
{:else if draft.start_mode === 'with_students'}
	<p class="notice">{t('round.startHint')}</p>
	<LocalLinkNotice />
{/if}

<style>
	fieldset { border: none; padding: 0; margin: 0 0 0.9rem; min-width: 0; }
	legend { font-size: 0.9rem; color: var(--muted); padding: 0; margin-bottom: 0.3rem; }
	.modes { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 0.75rem; }
	.mode {
		display: grid; gap: 0.25rem; align-content: start; cursor: pointer;
		border: 1px solid var(--border); border-radius: var(--radius); padding: 0.85rem 1rem; background: var(--surface);
	}
	.mode input { justify-self: start; margin: 0; }
	.chosen { border-color: var(--accent); background: var(--accent-soft); }
</style>
