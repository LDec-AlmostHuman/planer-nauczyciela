<script lang="ts">
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import { plainEquipment } from '#lib/studio.ts';
	import { itemAnchor } from '#lib/studio-items.ts';
	import type { ScenarioContent, ScenarioStep } from '#lib/studio-types.ts';
	import ItemTools from '../item/ItemTools.svelte';
	import TextList from './TextList.svelte';

	/** Teacher scenario: objectives, prior knowledge, timed steps with explanations and help.
	 * Each step ends with its item tools (lock, links, create again - Phase 09). Phase 17: the
	 * standard Polish layout - pupils' goals, methods, forms, aids, steps grouped by phase. */
	let { content }: { content: ScenarioContent } = $props();

	type Group = { phase: string; steps: { s: ScenarioStep; i: number }[] };
	const groups = $derived(
		content.steps.reduce<Group[]>((acc, s, i) => {
			const phase = s.phase ?? '';
			const last = acc[acc.length - 1];
			if (last && last.phase === phase) last.steps.push({ s, i });
			else acc.push({ phase, steps: [{ s, i }] });
			return acc;
		}, [])
	);
</script>

<TextList title={t('studio.objectives')} items={content.objectives} />
<TextList title={t('studio.studentGoals')} items={content.student_goals} />
<TextList title={t('studio.methods')} items={content.methods} />
<TextList title={t('studio.forms')} items={content.forms} />
<TextList title={t('studio.aids')} items={(content.aids ?? []).map(plainEquipment)} />
{#if content.prior_knowledge}
	<h4>{t('studio.priorKnowledge')}</h4>
	<p class="text">{content.prior_knowledge}</p>
{/if}

<h4>{t('studio.steps')}</h4>
{#each groups as g (g.steps[0].i)}
	{#if g.phase}<h5>{t(`studio.phase_${g.phase}` as TKey)}</h5>{/if}
	<ol class="steps" start={g.steps[0].i + 1}>
		{#each g.steps as { s, i } (i)}
			<li class="step" id={itemAnchor('scenario', `/steps/${i}`)}>
				<p><strong>{s.title}</strong> <span class="badge">{t('studio.minutes', { n: s.minutes })}</span></p>
				{#if s.teacher}<p class="text"><span class="muted">{t('studio.teacherDoes')}</span> {s.teacher}</p>{/if}
				{#if s.explanation}<p class="text"><span class="muted">{t('studio.explanation')}</span> {s.explanation}</p>{/if}
				<TextList title={t('studio.expectedAnswers')} items={s.expected_answers} small />
				<TextList title={t('studio.typicalMistakes')} items={s.typical_mistakes} small />
				<TextList title={t('studio.help')} items={s.help} small />
				<ItemTools path="/steps/{i}" />
			</li>
		{/each}
	</ol>
{/each}

{#if content.closure}
	<h4>{t('studio.closure')}</h4>
	<p class="text">{content.closure}</p>
{/if}

<style>
	h4 { font-size: 0.95rem; margin: 1rem 0 0.35rem; }
	h5 { font-size: 0.9rem; margin: 0.9rem 0 0.4rem; color: var(--muted); }
	p { margin: 0 0 0.35rem; }
	.text { white-space: pre-line; }
	.steps { margin: 0; padding-left: 1.25rem; display: grid; gap: 0.75rem; }
	.step { padding-bottom: 0.75rem; border-bottom: 1px solid var(--border); }
	.step:last-child { border-bottom: none; }
</style>
