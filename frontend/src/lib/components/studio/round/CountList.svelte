<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';

	/**
	 * Counted answers as labelled bars (Phase 11): student choices or "what helps you learn".
	 * The bar is a <meter> scaled to the largest count, so no inline widths are needed.
	 */
	let { items }: { items: { label: string; count: number }[] } = $props();

	const max = $derived(Math.max(1, ...items.map((i) => i.count)));
</script>

<ul class="counts">
	{#each items as item, i (i)}
		<li>
			<span class="label">{item.label}</span>
			<meter min="0" max={max} value={item.count} aria-label={t('round.countLabel', { label: item.label, n: item.count })}></meter>
			<strong class="n">{item.count}</strong>
		</li>
	{/each}
</ul>

<style>
	.counts { list-style: none; margin: 0; padding: 0; display: grid; gap: 0.45rem; }
	li { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 0.15rem 0.75rem; align-items: center; }
	.label { overflow-wrap: anywhere; }
	meter { grid-column: 1; width: 100%; height: 0.7rem; accent-color: var(--accent); }
	.n { grid-column: 2; grid-row: 1 / span 2; min-width: 2ch; text-align: right; }
</style>
