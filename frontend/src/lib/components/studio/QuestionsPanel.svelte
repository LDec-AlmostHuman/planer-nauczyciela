<script lang="ts">
	import { untrack } from 'svelte';
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';
	import type { Clarification } from '#lib/studio-types.ts';

	/**
	 * Phase 21 (the user: "loop of questions before the first prompt"; the pilot teacher: the assistant asks
	 * what it needs): up to three questions before the first proposal. Empty answers are fine;
	 * "Pomiń pytania" goes straight to the proposal.
	 */
	let {
		questions,
		busy,
		run
	}: {
		questions: Clarification[];
		busy: boolean;
		run: (method: string, path: string, body?: unknown) => Promise<boolean>;
	} = $props();

	// The panel is shown once per round of questions - the answers start from the stored ones.
	let answers = $state(untrack(() => questions.map((q) => q.answer)));

	// Phase 22 (B7): answering (or skipping) starts the proposal - with a paid key, after the tick.
	const cost = new CostGate();

	function send(e: SubmitEvent) {
		e.preventDefault();
		cost.go(() => run('POST', '/answers', { answers: answers.map((a) => a.trim()) }));
	}
</script>

<form class="card questions" onsubmit={send}>
	<h2>{t('studio.questionsTitle')}</h2>
	<p class="muted">{t('studio.questionsLead')}</p>
	<ol>
		{#each questions as q, i (i)}
			<li>
				<label for="studio-answer-{i}">{q.question}</label>
				<textarea
					id="studio-answer-{i}"
					rows="2"
					maxlength="1000"
					placeholder={t('studio.questionsAnswer')}
					bind:value={answers[i]}
				></textarea>
			</li>
		{/each}
	</ol>
	<div class="actions">
		<CostConfirm gate={cost} disabled={busy} />
		<button type="submit" class="btn" disabled={busy || !cost.ok}>{t('studio.questionsSend')}</button>
		<button
			type="button"
			class="btn secondary"
			onclick={() => cost.go(() => run('POST', '/answers', { skip: true }))}
			disabled={busy || !cost.ok}
		>
			{t('studio.questionsSkip')}
		</button>
	</div>
</form>

<style>
	.questions { display: grid; gap: 0.5rem; }
	.questions h2, .questions p { margin: 0; }
	ol { margin: 0; padding-left: 1.25rem; display: grid; gap: 0.75rem; }
	li label { display: block; font-weight: 600; margin-bottom: 0.3rem; overflow-wrap: anywhere; }
	textarea { width: 100%; box-sizing: border-box; }
	.actions { display: flex; gap: 0.75rem; flex-wrap: wrap; align-items: center; margin-top: 0.5rem; }
</style>
