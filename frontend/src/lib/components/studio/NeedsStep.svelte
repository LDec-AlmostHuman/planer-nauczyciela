<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { label, LEVELS, type WizardDraft } from '#lib/studio.ts';
	import { atLeast } from '#lib/studio-level.ts';
	import type { SourcesMode } from '#lib/studio-types.ts';
	import { uiLevel } from '#lib/ui-level.ts';
	import CustomizeSection from './CustomizeSection.svelte';
	import LessonSettings from './LessonSettings.svelte';
	import PackHint from './PackHint.svelte';
	import SourceLibrary from './SourceLibrary.svelte';

	/** Step 2 "Materiał i potrzeby": sources, what the class knows, notes, "Dostosuj".
	 * Phase 21: sources and the class's stage from the standard level on; difficulty and the
	 * teaching method (LessonSettings) at every level. */
	let {
		draft = $bindable(),
		subject,
		onfail
	}: {
		draft: WizardDraft;
		/** Phase 27: the lesson's subject - its sources come first. */
		subject: string;
		onfail: (e: unknown) => void;
	} = $props();

	const MODES: SourcesMode[] = ['only_mine', 'suggest'];
	const level = $derived(uiLevel());
	const std = $derived(atLeast(level, 'standard'));
</script>

<h2>{t('studio.step2')}</h2>
{#if std}
	<SourceLibrary bind:selected={draft.source_ids} {subject} {onfail} />

	<fieldset>
		<legend>{t('studio.sourcesMode')}</legend>
		{#each MODES as m (m)}
			<label class="check">
				<input type="radio" name="w-smode" value={m} bind:group={draft.sources_mode} />
				{label('smode', m)}
			</label>
		{/each}
	</fieldset>

	<div class="field">
		<label for="w-level">{t('studio.level')}</label>
		<select id="w-level" bind:value={draft.knowledge_level}>
			{#each LEVELS as lv (lv)}<option value={lv}>{label('level', lv)}</option>{/each}
		</select>
	</div>
{/if}

<LessonSettings bind:draft />

<div class="field">
	<label for="w-notes">{t('studio.notes')}</label>
	<textarea id="w-notes" bind:value={draft.notes} maxlength="1900" placeholder={t('studio.notesPlaceholder')}></textarea>
	<span class="muted">{t('studio.noStudentData')}</span>
</div>

<PackHint bind:draft exercises={atLeast(level, 'advanced')} />

<CustomizeSection bind:draft {level} />

<style>
	fieldset { border: none; padding: 0; margin: 0 0 0.9rem; min-width: 0; display: grid; gap: 0.35rem; }
	legend { font-size: 0.9rem; color: var(--muted); padding: 0; margin-bottom: 0.3rem; }
	.check { display: flex; gap: 0.5rem; align-items: center; }
</style>
