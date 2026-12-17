<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { DAYS_MAX, DAYS_MIN, MAX_OPTIONS, OPTION_MAX, QUESTION_MAX, type RoundDraft } from '#lib/student-round.ts';

	/**
	 * Round settings (Phase 11, CR-04): the question, up to 8 agreed options, the "what helps you
	 * learn" switch and how many days to collect. Used in wizard step 2 and in "Zmień pytanie".
	 */
	let { round = $bindable(), idPrefix = 'r' }: { round: RoundDraft; idPrefix?: string } = $props();

	function addOption() {
		if (round.options.length < MAX_OPTIONS) round.options.push('');
	}

	function removeOption(i: number) {
		round.options.splice(i, 1);
		if (!round.options.length) round.options.push('');
	}
</script>

<div class="field">
	<label for="{idPrefix}-question">{t('round.question')}</label>
	<textarea id="{idPrefix}-question" bind:value={round.question} maxlength={QUESTION_MAX} required></textarea>
</div>

<fieldset>
	<legend>{t('round.options')}</legend>
	<ol class="options">
		{#each round.options as _, i (i)}
			<li class="field">
				<span class="row">
					<input
						bind:value={round.options[i]}
						maxlength={OPTION_MAX}
						placeholder={t('round.optionLabel', { n: i + 1 })}
						aria-label={t('round.optionLabel', { n: i + 1 })}
					/>
					<button type="button" class="btn secondary" onclick={() => removeOption(i)} aria-label={t('round.removeOptionLabel', { n: i + 1 })}>
						{t('round.removeOption')}
					</button>
				</span>
			</li>
		{/each}
	</ol>
	{#if round.options.length < MAX_OPTIONS}
		<button type="button" class="btn secondary" onclick={addOption}>{t('round.addOption')}</button>
	{/if}
	<span class="muted">{t('round.optionsHint', { n: MAX_OPTIONS })}</span>
</fieldset>

<label class="check">
	<input type="checkbox" bind:checked={round.ask_preferences} />
	{t('round.askPreferences')}
</label>

<div class="field days">
	<label for="{idPrefix}-days">{t('round.closesIn')}</label>
	<input id="{idPrefix}-days" type="number" min={DAYS_MIN} max={DAYS_MAX} step="1" bind:value={round.closes_in_days} required />
	<span class="muted">{t('round.closesInHint')}</span>
</div>

<style>
	fieldset { border: none; padding: 0; margin: 0 0 0.9rem; min-width: 0; display: grid; gap: 0.4rem; justify-items: start; }
	legend { font-size: 0.9rem; color: var(--muted); padding: 0; margin-bottom: 0.3rem; }
	.options { margin: 0; padding: 0; list-style: none; display: grid; gap: 0.4rem; width: 100%; }
	.options .field { margin: 0; }
	.row { display: flex; gap: 0.5rem; align-items: center; min-width: 0; }
	.row input { flex: 1; }
	.check { display: flex; gap: 0.5rem; align-items: center; margin-bottom: 0.9rem; }
	.days { max-width: 16rem; }
</style>
