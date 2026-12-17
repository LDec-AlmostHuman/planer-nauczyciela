<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { correctOption, type CheckQuestion } from '#lib/studio-full-pack-types.ts';

	/**
	 * Phase 23 Stage 1 (the pilot teacher's prototype: "Sprawdź, co potrafisz"): the review's "Czy
	 * potrafię…?" list, ticked, and its check question, answered - both in the pupil's browser
	 * only; nothing is sent or kept. A wrong answer shows the hint, the right one the feedback.
	 * A question whose answer is not one of its options is shown without the check.
	 * Stage 3 (A2, 2026-12-12): for a signed-in pupil the page passes `onanswer` and `ontick` - the
	 * teacher then sees how the check went; the lead says so (`shared`).
	 */
	let {
		checklist = [],
		check = null,
		shared = false,
		onanswer,
		ontick
	}: {
		checklist?: string[];
		check?: CheckQuestion | null;
		shared?: boolean;
		onanswer?: (right: boolean) => void;
		ontick?: (ticked: number, items: number) => void;
	} = $props();

	let ticked = $state<boolean[]>([]);
	let chosen = $state<number | null>(null);
	let result = $state<'right' | 'wrong' | 'none' | null>(null);
	const right = $derived(check ? correctOption(check) : null);

	function verify() {
		if (chosen === null) result = 'none';
		else {
			result = chosen === right ? 'right' : 'wrong';
			onanswer?.(result === 'right');
		}
	}
</script>

<p class="pp-muted">{t(shared ? 'adaptation.checkLeadShared' : 'pupilClass.checkLead')}</p>
{#if checklist.length}
	<div class="pp-block">
		<h3>{t('pupilClass.canI')}</h3>
		<ul class="ticks">
			{#each checklist as c, i (i)}
				<li><label><input type="checkbox" bind:checked={ticked[i]} onchange={() => ontick?.(ticked.filter(Boolean).length, checklist.length)} /> <span>{c}</span></label></li>
			{/each}
		</ul>
	</div>
{/if}
{#if check}
	<form
		class="pp-check"
		onsubmit={(e) => {
			e.preventDefault();
			verify();
		}}
	>
		<fieldset>
			<legend><strong>{t('pupilClass.question')}:</strong> <span class="pp-text">{check.text}</span></legend>
			{#each check.options as o, i (i)}
				<label class="option">
					<input
						type="radio"
						name="check"
						value={i}
						checked={chosen === i}
						onchange={() => {
							chosen = i;
							result = null;
						}}
					/>
					<span>{String.fromCharCode(97 + i)}) {o}</span>
				</label>
			{/each}
		</fieldset>
		{#if right !== null}
			<div><button type="submit" class="btn">{t('pupilClass.checkAnswer')}</button></div>
		{:else if check.hint}
			<p class="pp-hint">{t('pupilClass.hint', { text: check.hint })}</p>
		{/if}
		<div aria-live="polite">
			{#if result === 'none'}
				<p>{t('pupilClass.pickOne')}</p>
			{:else if result === 'right'}
				<p class="good"><strong>{t('pupilClass.right')}</strong> {check.feedback}</p>
			{:else if result === 'wrong'}
				<p class="bad"><strong>{t('pupilClass.wrong')}</strong></p>
				{#if check.hint}<p class="pp-hint">{t('pupilClass.hint', { text: check.hint })}</p>{/if}
			{/if}
		</div>
	</form>
{/if}

<style>
	.ticks { list-style: none; padding-left: 0; }
	.ticks label, .option { display: flex; gap: 0.6rem; align-items: flex-start; cursor: pointer; }
	.ticks input, .option input { margin-top: 0.3rem; width: 1.1rem; height: 1.1rem; flex: none; }
	fieldset { border: 0; margin: 0; padding: 0; display: grid; gap: 0.5rem; min-width: 0; }
	legend { padding: 0; margin-bottom: 0.4rem; }
	.option { padding: 0.45rem 0.6rem; border-radius: 6px; background: var(--pp-surface); border: 1px solid var(--pp-border); }
	.option:has(input:checked) { border-color: var(--pp-accent); }
	.good { color: var(--pp-accent); }
	.bad { font-weight: 600; }
</style>
