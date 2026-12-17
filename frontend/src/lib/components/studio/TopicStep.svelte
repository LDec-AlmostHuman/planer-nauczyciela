<script lang="ts">
	import { cat, subjectOf } from '#lib/catalog.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { className } from '#lib/studio-home.ts';
	import type { WizardDraft } from '#lib/studio.ts';
	import { atLeast } from '#lib/studio-level.ts';
	import type { ClassSummary, Reference } from '#lib/types.ts';
	import { uiLevel } from '#lib/ui-level.ts';
	import PlanTopicPicker from './PlanTopicPicker.svelte';
	import StartModeCards from './StartModeCards.svelte';

	/** Step 1 "Temat i klasa": where, what, how long and how to start (Phase 21: the start mode
	 * from the standard level on; the simple level starts with proposals to choose from). */
	let {
		draft = $bindable(),
		classes,
		reference
	}: { draft: WizardDraft; classes: ClassSummary[]; reference: Reference | null } = $props();

	const GRADES = [1, 2, 3, 4, 5, 6, 7, 8];
	const DURATIONS = ['45', '90', 'own'] as const;
	const quick = $derived(draft.class_id === 'quick');
</script>

<h2>{t('studio.step1')}</h2>
<div class="field">
	<label for="w-class">{t('studio.class')}</label>
	<select id="w-class" bind:value={draft.class_id} required>
		<option value="" disabled>{t('classes.choose')}</option>
		{#each classes as c (c.id)}
			<option value={c.id}>{className(c, classes)} - {subjectOf(c)}</option>
		{/each}
		<option value="quick">{t('studio.quickOption')}</option>
	</select>
</div>

{#if quick}
	<div class="grid">
		<div class="field">
			<label for="w-type">{t('classes.schoolType')}</label>
			<select id="w-type" bind:value={draft.school_type} required>
				<option value="" disabled>{t('classes.choose')}</option>
				{#each reference?.school_types ?? [] as code (code)}<option value={code}>{cat('st', code)}</option>{/each}
			</select>
		</div>
		<div class="field">
			<label for="w-grade">{t('classes.grade')}</label>
			<select id="w-grade" bind:value={draft.grade}>
				{#each GRADES as g (g)}<option value={g}>{g}</option>{/each}
			</select>
		</div>
		<div class="field">
			<label for="w-subject">{t('classes.subject')}</label>
			<select id="w-subject" bind:value={draft.subject} required>
				<option value="" disabled>{t('classes.choose')}</option>
				{#each reference?.subjects ?? [] as code (code)}<option value={code}>{cat('sub', code)}</option>{/each}
			</select>
		</div>
		<div class="field">
			<label for="w-count">{t('studio.studentsCount')}</label>
			<input id="w-count" type="number" min="1" max="60" bind:value={draft.students_count} />
		</div>
	</div>
{/if}

<PlanTopicPicker bind:draft />

<div class="field">
	<label for="w-topic">{t('studio.topic')}</label>
	<input id="w-topic" bind:value={draft.topic} maxlength="200" placeholder={t('studio.topicPlaceholder')} required />
</div>

<fieldset>
	<legend>{t('studio.duration')}</legend>
	<div class="choices">
		{#each DURATIONS as d (d)}
			<label class="check">
				<input type="radio" name="w-duration" value={d} bind:group={draft.duration} />
				{t(d === 'own' ? 'studio.durationOwn' : 'studio.minutes', { n: d })}
			</label>
		{/each}
		{#if draft.duration === 'own'}
			<span class="field own">
				<input type="number" min="10" max="180" bind:value={draft.own_minutes} aria-label={t('studio.durationOwnLabel')} />
			</span>
		{/if}
	</div>
</fieldset>

{#if atLeast(uiLevel(), 'standard')}
	<StartModeCards bind:draft />
{/if}

<style>
	.grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); gap: 0 1rem; }
	fieldset { border: none; padding: 0; margin: 0 0 0.9rem; min-width: 0; }
	legend { font-size: 0.9rem; color: var(--muted); padding: 0; margin-bottom: 0.3rem; }
	.choices { display: flex; flex-wrap: wrap; gap: 0.5rem 1.25rem; align-items: center; }
	.check { display: flex; gap: 0.4rem; align-items: center; }
	.own { width: 6.5rem; margin: 0; }
</style>
