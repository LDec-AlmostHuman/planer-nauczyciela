<script lang="ts">
	import { api, ApiError } from '#lib/api.ts';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { ANSWER_MAX, PREFERENCES, prefLabel } from '#lib/student-round.ts';
	import type { PublicAnswer, PublicRound } from '#lib/studio-types.ts';

	/**
	 * The student's anonymous answer (Phase 11, CR-04): an optional question or example (no names -
	 * the page says so, the backend removes e-mails and phone numbers), ticked options and, when
	 * asked, what helps them learn. `ondone` switches the page to "thanks" or "closed".
	 */
	let {
		round,
		token,
		ondone
	}: { round: PublicRound; token: string; ondone: (view: 'thanks' | 'closed') => void } = $props();

	let text = $state('');
	let choices = $state<number[]>([]);
	let prefs = $state<string[]>([]);
	let sending = $state(false);
	let error = $state('');

	const empty = $derived(!text.trim() && !choices.length && !prefs.length);

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		if (empty) {
			error = t('pupil.empty');
			return;
		}
		sending = true;
		error = '';
		const body: PublicAnswer = { choices: [...choices].sort((a, b) => a - b), preferences: prefs };
		if (text.trim()) body.question = text.trim();
		try {
			await api('POST', `/api/public/round/${encodeURIComponent(token)}`, body);
			ondone('thanks');
		} catch (err) {
			if (err instanceof ApiError && err.code === 'round_closed') ondone('closed');
			else error = errorText(err);
		} finally {
			sending = false;
		}
	}
</script>

<form class="card answer" onsubmit={submit}>
	<h2>{round.question}</h2>
	<p class="notice warn">{t('pupil.anonymous')}</p>

	<div class="field">
		<label for="pupil-text">{t('pupil.answerLabel')}</label>
		<textarea id="pupil-text" bind:value={text} maxlength={ANSWER_MAX} aria-describedby="pupil-count"></textarea>
		<span id="pupil-count" class="muted count">{t('pupil.chars', { n: text.length, max: ANSWER_MAX })}</span>
	</div>

	{#if round.options.length}
		<fieldset>
			<legend>{t('pupil.choicesLabel')}</legend>
			{#each round.options as option, i (i)}
				<label class="check">
					<input type="checkbox" value={i} bind:group={choices} />
					<span>{option}</span>
				</label>
			{/each}
		</fieldset>
	{/if}

	{#if round.ask_preferences}
		<fieldset>
			<legend>{t('pupil.prefsLabel')}</legend>
			{#each PREFERENCES as code (code)}
				<label class="check">
					<input type="checkbox" value={code} bind:group={prefs} />
					<span>{prefLabel(code)}</span>
				</label>
			{/each}
		</fieldset>
	{/if}

	{#if error}<div class="notice error" role="alert">{error}</div>{/if}
	<p class="muted">{t('pupil.privacy')}</p>
	<button type="submit" class="btn big" disabled={sending}>{t(sending ? 'pupil.sending' : 'pupil.submit')}</button>
</form>

<style>
	.answer { display: grid; gap: 0.9rem; min-width: 0; }
	.answer h2 { margin: 0; overflow-wrap: anywhere; }
	.answer p { margin: 0; }
	.field { margin: 0; }
	.count { justify-self: end; }
	fieldset { border: none; padding: 0; margin: 0; min-width: 0; display: grid; gap: 0.25rem; }
	legend { font-size: 0.95rem; font-weight: 600; padding: 0; margin-bottom: 0.4rem; }
	.check { display: flex; gap: 0.6rem; align-items: flex-start; padding: 0.4rem 0; cursor: pointer; overflow-wrap: anywhere; }
	.check input { width: 1.15rem; height: 1.15rem; margin: 0.15rem 0 0; flex-shrink: 0; }
	.big { font-size: 1.05rem; padding: 0.7rem 1.4rem; width: 100%; }
</style>
