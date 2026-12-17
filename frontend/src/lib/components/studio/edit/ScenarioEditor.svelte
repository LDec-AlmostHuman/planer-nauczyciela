<script lang="ts">
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import type { ScenarioContent } from '#lib/studio-types.ts';
	import LinesField from './LinesField.svelte';
	import NumberField from './NumberField.svelte';
	import TextField from './TextField.svelte';

	let { content = $bindable() }: { content: ScenarioContent } = $props();

	// Phase 17: the standard layout fields (missing in scenarios made before it).
	content.student_goals ??= [];
	content.methods ??= [];
	content.forms ??= [];
	content.aids ??= [];
	for (const st of content.steps) st.phase ??= '';
	const PHASES = ['', 'intro', 'main', 'summary'];
</script>

<LinesField bind:value={content.objectives} id="sc-obj" label={t('studio.objectivesEdit')} />
<LinesField bind:value={content.student_goals} id="sc-goals" label={t('studio.studentGoalsEdit')} />
<LinesField bind:value={content.methods} id="sc-methods" label={t('studio.methodsEdit')} />
<LinesField bind:value={content.forms} id="sc-forms" label={t('studio.formsEdit')} />
<LinesField bind:value={content.aids} id="sc-aids" label={t('studio.aidsEdit')} />
<TextField bind:value={content.prior_knowledge} id="sc-prior" label={t('studio.priorKnowledge')} area />
{#each content.steps as s, i (i)}
	<fieldset>
		<legend>{t('studio.stepNo', { n: i + 1 })}</legend>
		<div class="field">
			<label for="sc-{i}-phase">{t('studio.phaseLabel')}</label>
			<select id="sc-{i}-phase" bind:value={s.phase}>
				{#each PHASES as p (p)}<option value={p}>{t(`studio.phase_${p}` as TKey)}</option>{/each}
			</select>
		</div>
		<TextField bind:value={s.title} id="sc-{i}-title" label={t('studio.stepTitle')} />
		<NumberField bind:value={s.minutes} id="sc-{i}-min" label={t('studio.phaseMinutes')} />
		<TextField bind:value={s.teacher} id="sc-{i}-teacher" label={t('studio.teacherDoes')} area />
		<TextField bind:value={s.explanation} id="sc-{i}-expl" label={t('studio.explanation')} area />
		<LinesField bind:value={s.expected_answers} id="sc-{i}-ans" label={t('studio.expectedAnswersEdit')} />
		<LinesField bind:value={s.typical_mistakes} id="sc-{i}-mis" label={t('studio.typicalMistakesEdit')} />
		<LinesField bind:value={s.help} id="sc-{i}-help" label={t('studio.helpEdit')} />
	</fieldset>
{/each}
<TextField bind:value={content.closure} id="sc-closure" label={t('studio.closure')} area />
