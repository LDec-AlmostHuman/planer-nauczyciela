<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';

	/**
	 * Phase 23 Stage 2, step H2: the slips with the new PINs - one per register number, to cut out
	 * and hand to the pupils. The PINs are shown only here and only now (Planer keeps their hashes),
	 * so the teacher prints them before leaving the page. "Drukuj kartki" prints the slips alone.
	 */
	let {
		slips,
		className,
		code,
		link,
		onhide
	}: {
		slips: { number: number; pin: string }[];
		className: string;
		code: string | null;
		link: string;
		onhide: () => void;
	} = $props();

	let list = $state<HTMLOListElement | null>(null);

	/** Print the slips alone: a copy on its own sheet at the top of the page, everything else left
	 * out of the printout (hidden content would still take its height - blank pages). */
	function print() {
		if (!list) return;
		const sheet = document.createElement('div');
		sheet.className = 'print-slips-sheet';
		sheet.append(list.cloneNode(true));
		document.body.append(sheet);
		document.body.classList.add('print-slips');
		const done = () => {
			document.body.classList.remove('print-slips');
			sheet.remove();
			window.removeEventListener('afterprint', done);
		};
		window.addEventListener('afterprint', done);
		window.print();
	}
</script>

<div class="notice warn slips-box">
	<h3>{t('homework.slipsTitle')}</h3>
	<p>{t('homework.slipsLead')}</p>
	<div class="actions">
		<button type="button" class="btn" onclick={print}>{t('homework.print')}</button>
		<button type="button" class="btn secondary" onclick={onhide}>{t('homework.hideSlips')}</button>
	</div>
	<ol class="slips" bind:this={list} aria-label={t('homework.slipsTitle')}>
		{#each slips as s (s.number)}
			<li class="slip">
				<strong>{t('homework.slipClass', { name: className })}</strong>
				{#if code}
					<span>{t('homework.slipCode')}: <b class="mono">{code}</b></span>
					<small class="link">{link}</small>
				{/if}
				<span class="big">{t('homework.slipNumber')}: <b>{s.number}</b></span>
				<span class="big">{t('homework.slipPin')}: <b class="mono">{s.pin}</b></span>
				<small>{t('homework.slipHow')}</small>
			</li>
		{/each}
	</ol>
</div>

<style>
	.slips-box { display: grid; gap: 0.6rem; }
	.slips-box h3, .slips-box p { margin: 0; }
	.actions { display: flex; gap: 0.5rem; flex-wrap: wrap; }
	.slips { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(14rem, 1fr)); gap: 0.5rem; }
	.slip { display: grid; gap: 0.25rem; padding: 0.7rem 0.8rem; border: 1px dashed var(--border); border-radius: 6px; background: var(--surface); }
	.big { font-size: 1.05rem; }
	.mono { font-variant-numeric: tabular-nums; letter-spacing: 0.08em; }
	.link { overflow-wrap: anywhere; color: var(--muted); }
	:global(.print-slips-sheet) { display: none; }
	@media print {
		:global(body.print-slips > *:not(.print-slips-sheet)) { display: none !important; }
		:global(body.print-slips) { background: #fff; }
		:global(body.print-slips .print-slips-sheet) { display: block; }
		:global(.print-slips-sheet .slips) { grid-template-columns: repeat(3, 1fr); gap: 0; }
		:global(.print-slips-sheet .slip) { break-inside: avoid; border-radius: 0; background: #fff; color: #000; }
	}
</style>
