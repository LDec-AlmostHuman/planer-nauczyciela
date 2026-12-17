<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { label } from '#lib/studio.ts';
	import type { QuizContent, QuizQuestion, TestContent } from '#lib/studio-types.ts';
	import LinesField from './LinesField.svelte';
	import NumberField from './NumberField.svelte';
	import ScaleEditor from './ScaleEditor.svelte';
	import TextField from './TextField.svelte';

	/** Phase 21: also the test (sprawdzian) - the same groups, its grading scale instead of the
	 * quiz's grading rule. */
	let { content = $bindable(), kind = 'quiz' }: { content: QuizContent | TestContent; kind?: 'quiz' | 'test' } =
		$props();
	const id = $derived(kind === 'quiz' ? 'qz' : 'ts');

	const QKINDS: QuizQuestion['kind'][] = ['open', 'choice', 'calc'];
</script>

<TextField bind:value={content.title} id="{id}-title" label={t('studio.materialTitle')} />
<NumberField bind:value={content.minutes} id="{id}-min" label={t('studio.phaseMinutes')} />
{#each content.variants as v, i (v.name)}
	<fieldset>
		<legend>{t('studio.quizVariant', { name: v.name })}</legend>
		{#each v.questions as q, j (j)}
			<div class="item">
				<TextField bind:value={q.text} id="{id}-{i}-{j}-text" label={t('studio.questionNo', { n: j + 1 })} area />
				<div class="row">
					<div class="field">
						<label for="{id}-{i}-{j}-kind">{t('studio.questionKind')}</label>
						<select id="{id}-{i}-{j}-kind" bind:value={q.kind}>
							{#each QKINDS as k (k)}<option value={k}>{label('qkind', k)}</option>{/each}
						</select>
					</div>
					<NumberField bind:value={q.points} id="{id}-{i}-{j}-pts" label={t('studio.pointsEdit')} max={100} />
				</div>
				{#if q.kind === 'choice'}
					<LinesField bind:value={q.options} id="{id}-{i}-{j}-opt" label={t('studio.optionsEdit')} />
				{/if}
				<TextField bind:value={q.answer} id="{id}-{i}-{j}-ans" label={t('studio.answer')} area />
			</div>
		{/each}
	</fieldset>
{/each}
{#if 'grading' in content}
	<TextField bind:value={content.grading} id="{id}-grading" label={t('studio.grading')} area />
{:else}
	<ScaleEditor bind:scale={content.scale} {id} />
{/if}

<style>
	.item { border-top: 1px solid var(--border); padding-top: 0.6rem; }
	.row { display: grid; grid-template-columns: repeat(auto-fit, minmax(140px, 1fr)); gap: 0 0.75rem; }
</style>
