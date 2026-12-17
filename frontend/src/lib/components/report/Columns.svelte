<script lang="ts">
	import type { Column } from '#lib/report.ts';

	/**
	 * Step A4: a small column chart of one thing over time (one colour, one axis). The value stands
	 * on every column while there are few, on the highest and the last one otherwise; the rest is in
	 * the tooltip. The tables below hold the same numbers.
	 */
	let { items, name }: { items: Column[]; name: string } = $props();

	const top = $derived(items.reduce((best, c, i) => (c.share > items[best].share ? i : best), 0));
	const said = (i: number) => items.length <= 8 || i === top || i === items.length - 1;
</script>

<ol class="columns" aria-label={name}>
	{#each items as c, i (i)}
		<li title={c.title}>
			<span class="value" aria-hidden="true">{said(i) ? c.text : ''}</span>
			<span class="track" aria-hidden="true"><span class="fill" style:height={`${Math.round(c.share * 100)}%`}></span></span>
			<span class="label" aria-hidden="true">{c.label}</span>
			<span class="sr">{c.title}</span>
		</li>
	{/each}
</ol>

<style>
	.columns { list-style: none; margin: 0; padding: 0; display: grid; grid-auto-flow: column; grid-auto-columns: minmax(0, 4.5rem); gap: 0.4rem; }
	li { position: relative; display: grid; gap: 0.2rem; justify-items: center; }
	.value { font-size: 0.8rem; font-variant-numeric: tabular-nums; min-height: 1.2rem; white-space: nowrap; }
	.track { width: 100%; height: 6rem; display: flex; align-items: flex-end; justify-content: center; border-bottom: 1px solid var(--border); }
	.fill { width: 60%; max-width: 1.6rem; background: var(--accent); border-radius: 4px 4px 0 0; print-color-adjust: exact; -webkit-print-color-adjust: exact; }
	li:hover .fill { opacity: 0.8; }
	.label { width: 100%; font-size: 0.75rem; color: var(--muted); text-align: center; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
</style>
