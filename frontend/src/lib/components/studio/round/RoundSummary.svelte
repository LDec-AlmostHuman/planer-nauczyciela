<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { prefLabel } from '#lib/student-round.ts';
	import type { Round, RoundQuestion } from '#lib/studio-types.ts';
	import CountList from './CountList.svelte';

	/**
	 * Live summary of a round (Phase 11, CR-04): option and preference counts, and the students'
	 * questions with a hide toggle - hidden entries never reach the AI. `readonly` (static demo)
	 * shows the list without the toggles.
	 */
	let {
		round,
		busy,
		readonly,
		ontoggle
	}: { round: Round; busy: boolean; readonly: boolean; ontoggle: (q: RoundQuestion) => void } = $props();

	const options = $derived(round.summary.options);
	const prefs = $derived(round.summary.preferences.map((p) => ({ label: prefLabel(p.code), count: p.count })));
	const questions = $derived(round.summary.questions);
</script>

<div class="summary">
	{#if !round.responses}
		<p class="muted">{t('round.noAnswers')}</p>
	{/if}
	{#if options.length}
		<div>
			<h3>{t('round.summaryOptions')}</h3>
			<CountList items={options} />
		</div>
	{/if}
	{#if round.ask_preferences && prefs.length}
		<div>
			<h3>{t('round.summaryPrefs')}</h3>
			<CountList items={prefs} />
		</div>
	{/if}
	<div>
		<h3>{t('round.summaryQuestions')}</h3>
		{#if questions.length}
			{#if !readonly}<p class="muted">{t('round.moderationHint')}</p>{/if}
			<ul class="list">
				{#each questions as q (q.id)}
					<li class:hidden={q.hidden}>
						<span class="text">
							{q.text}
							{#if q.hidden}<span class="badge warn">{t('round.hidden')}</span>{/if}
						</span>
						{#if !readonly}
							<button type="button" class="btn secondary" onclick={() => ontoggle(q)} disabled={busy}>
								{t(q.hidden ? 'round.show' : 'round.hide')}
							</button>
						{/if}
					</li>
				{/each}
			</ul>
		{:else}
			<p class="muted">{t('round.noQuestions')}</p>
		{/if}
	</div>
</div>

<style>
	.summary { display: grid; gap: 1.1rem; }
	.summary p { margin: 0 0 0.35rem; }
	h3 { font-size: 0.95rem; margin: 0 0 0.45rem; }
	.list li { align-items: center; flex-wrap: nowrap; }
	.text { overflow-wrap: anywhere; min-width: 0; }
	.hidden .text { color: var(--muted); text-decoration: line-through; }
	.hidden .badge { text-decoration: none; }
	.list button { flex-shrink: 0; }
</style>
