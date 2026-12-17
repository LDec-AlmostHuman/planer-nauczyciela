<script lang="ts">
	import { periodLabel } from '#lib/catalog.ts';
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import type { Outline, Unit } from '#lib/types.ts';

	/**
	 * Read-only year plan: one row per unit, a bar over its teaching periods and a diamond
	 * at the last period when the unit ends with a milestone. Drawn in SVG so every position
	 * is a plain attribute (no inline styles); unit names sit in an HTML column beside it.
	 */
	let { outline, zjazd }: { outline: Outline; zjazd: boolean } = $props();

	// Geometry in px; ROW and HEAD must match the .name and .corner heights below.
	const COL = 40;
	const ROW = 32;
	const HEAD = 28;
	const BAR = 8;
	const DIAMOND = 7;

	const kind = $derived<'zjazd' | 'week'>(zjazd ? 'zjazd' : 'week');
	const units = $derived(outline.units);
	const periods = $derived(Math.max(1, ...units.map((u) => u.to_period)));
	const columns = $derived(Array.from({ length: periods }, (_, i) => i + 1));
	const width = $derived(periods * COL);
	const height = $derived(HEAD + units.length * ROW);

	const label = (index: number) => periodLabel({ kind, index });
	const rowY = (row: number) => HEAD + row * ROW;
	const msKey = (k: string) => `programme.ms_${k}` as TKey;

	function barTitle(u: Unit): string {
		return t('programme.ganttBar', {
			i: u.index,
			title: u.title,
			from: label(u.from_period),
			to: label(u.to_period),
			n: u.lessons
		});
	}

	/** Diamond corners around the centre of the unit's last period column. */
	function diamond(u: Unit, row: number): string {
		const cx = (u.to_period - 0.5) * COL;
		const cy = rowY(row) + ROW / 2;
		return `${cx},${cy - DIAMOND} ${cx + DIAMOND},${cy} ${cx},${cy + DIAMOND} ${cx - DIAMOND},${cy}`;
	}
</script>

<section class="card">
	<h2>{t('programme.ganttTitle')}</h2>
	<p class="lead">{t('programme.ganttLead')}</p>
	<div class="gantt">
		<div class="names">
			<div class="corner"></div>
			{#each units as u (u.index)}
				<div class="name" title={u.title}>
					<span class="full">{t('programme.unit', { i: u.index })}: {u.title}</span>
					<span class="short">{t('programme.unit', { i: u.index })}</span>
				</div>
			{/each}
		</div>
		<div class="scroll">
			<svg {width} {height} viewBox="0 0 {width} {height}" role="img" aria-label={t('programme.ganttTitle')}>
				{#each columns as c (c)}
					<line class="grid" x1={c * COL} y1="0" x2={c * COL} y2={height} />
					<text class="axis" x={(c - 0.5) * COL} y={HEAD / 2 + 4}>{label(c)}</text>
				{/each}
				{#each units as u, row (u.index)}
					<line class="grid" x1="0" y1={rowY(row)} x2={width} y2={rowY(row)} />
					<rect
						class="bar"
						x={(u.from_period - 1) * COL + 3}
						y={rowY(row) + BAR}
						width={Math.max(1, u.to_period - u.from_period + 1) * COL - 6}
						height={ROW - 2 * BAR}
						rx="4"
					>
						<title>{barTitle(u)}</title>
					</rect>
					{#if u.milestone}
						<polygon class="milestone" points={diamond(u, row)}>
							<title>{t('programme.ganttMilestone', { kind: t(msKey(u.milestone.kind)), title: u.milestone.title })}</title>
						</polygon>
					{/if}
				{/each}
			</svg>
		</div>
	</div>
</section>

<style>
	.gantt { display: grid; grid-template-columns: minmax(8rem, 16rem) 1fr; border: 1px solid var(--border); border-radius: 8px; }
	.names { border-right: 1px solid var(--border); min-width: 0; }
	.corner { height: 28px; }
	.name {
		height: 32px; line-height: 32px; padding: 0 0.6rem; font-size: 0.85rem;
		white-space: nowrap; overflow: hidden; text-overflow: ellipsis; border-top: 1px solid var(--border);
	}
	.scroll { overflow-x: auto; min-width: 0; }
	svg { display: block; }
	.grid { stroke: var(--border); stroke-width: 1; }
	.axis { fill: var(--muted); font-size: 11px; text-anchor: middle; }
	.bar { fill: var(--accent); }
	.milestone { fill: var(--warn-border); stroke: var(--surface); stroke-width: 1.5; }
	.short { display: none; }
	/* Phones: short unit labels so the chart keeps most of the width. */
	@media (max-width: 600px) {
		.gantt { grid-template-columns: 5rem 1fr; }
		.full { display: none; }
		.short { display: inline; }
	}
</style>
