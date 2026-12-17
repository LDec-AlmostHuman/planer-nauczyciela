<script lang="ts">
	import { features } from '#lib/features.svelte.ts';
	import { suggestedExtra } from '#lib/homework.ts';
	import { t } from '#lib/i18n/translations.ts';

	/**
	 * Phase 23 Stage 2, step H3: a homework's window (from - until, the browser's local time), the
	 * optional time limit counted from the pupil's own start, and "Blokuj kopiowanie i wklejanie".
	 * Step A5: "Dostosuj do uczniów" with the minutes added for pupils with "więcej czasu".
	 */
	let {
		opens = $bindable(),
		closes = $bindable(),
		minutes = $bindable(),
		blockPaste = $bindable(),
		adapt = $bindable(),
		extraMinutes = $bindable()
	}: { opens: string; closes: string; minutes: number | null; blockPaste: boolean; adapt: boolean; extraMinutes: number | null } = $props();

	function setAdapt(on: boolean) {
		adapt = on;
		if (on && minutes && extraMinutes === null) extraMinutes = suggestedExtra(minutes);
	}
</script>

<section class="card settings" aria-labelledby="hw-window">
	<h2 id="hw-window">{t('homework.windowTitle')}</h2>
	<div class="row">
		<label>
			<span>{t('homework.opensLabel')}</span>
			<input type="datetime-local" bind:value={opens} />
		</label>
		<label>
			<span>{t('homework.closesLabel')}</span>
			<input type="datetime-local" bind:value={closes} />
		</label>
		<label>
			<span>{t('homework.minutesLabel')}</span>
			<input
				type="number"
				min="1"
				max="300"
				value={minutes ?? ''}
				oninput={(e) => {
					const v = e.currentTarget.value;
					minutes = v === '' ? null : Number(v);
				}}
			/>
		</label>
	</div>
	<small class="muted">{t('homework.minutesHint')}</small>
	<label class="check">
		<input type="checkbox" bind:checked={blockPaste} />
		<span>{t('homework.blockPaste')}</span>
	</label>
	<small class="muted">{t('homework.blockPasteHint')}</small>
	{#if features.adaptation}
		<label class="check">
			<input type="checkbox" checked={adapt} onchange={(e) => setAdapt(e.currentTarget.checked)} />
			<span>{t('homework.adapt')}</span>
		</label>
		<small class="muted">{t('homework.adaptHint')}</small>
		{#if adapt && minutes}
			<div class="row">
				<label>
					<span>{t('homework.extraLabel')}</span>
					<input
						type="number"
						min="0"
						max="300"
						value={extraMinutes ?? ''}
						oninput={(e) => {
							const v = e.currentTarget.value;
							extraMinutes = v === '' ? null : Number(v);
						}}
					/>
				</label>
			</div>
			<small class="muted">{t('homework.extraHint')}</small>
		{/if}
	{/if}
</section>

<style>
	.settings { display: grid; gap: 0.5rem; }
	.settings h2 { margin: 0; }
	.row { display: flex; gap: 0.9rem; flex-wrap: wrap; }
	.row label { display: grid; gap: 0.25rem; }
	.row label span { font-weight: 600; font-size: 0.92rem; }
	/* H7 (2026-12-11): the app's field look (app.css `.field`) - without it the browser's own font and black frame showed. */
	.row input { font: inherit; color: var(--text); background: var(--surface); border: 1px solid var(--border); border-radius: 8px; padding: 0.45rem 0.6rem; }
	.row input:focus { outline: 2px solid var(--accent); outline-offset: 1px; }
	.row input[type='number'] { width: 7rem; }
	.check { display: flex; gap: 0.5rem; align-items: center; font-weight: 600; }
</style>
