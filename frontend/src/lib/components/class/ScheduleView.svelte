<script lang="ts">
	import { dateRange, periodLabel } from '#lib/catalog.ts';
	import { fmtDay, t } from '#lib/i18n/translations.ts';
	import type { Schedule } from '#lib/types.ts';
	import ScheduleTotals from './ScheduleTotals.svelte';

	let { schedule, zjazd }: { schedule: Schedule; zjazd: boolean } = $props();
</script>

<ScheduleTotals {schedule} {zjazd} />
<ul class="list">
	{#each schedule.periods as p (p.kind + p.index)}
		<li>
			<span><strong>{periodLabel(p)}</strong> <span class="muted">{dateRange(p.start, p.end)}</span></span>
			<span class="lessons">
				{#each p.slots as s (s.seq)}
					<span class="badge">{t('calendar.lessonShort', { n: s.seq })} {fmtDay(s.date)}</span>
				{/each}
			</span>
		</li>
	{/each}
</ul>

<style>
	.lessons { display: flex; flex-wrap: wrap; gap: 0.35rem; }
	.lessons .badge { white-space: nowrap; }
</style>
