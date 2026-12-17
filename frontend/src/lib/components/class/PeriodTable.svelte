<script lang="ts">
	import { dateRange, periodLabel } from '#lib/catalog.ts';
	import { t } from '#lib/i18n/translations.ts';
	import type { Schedule } from '#lib/types.ts';
	import ScheduleTotals from './ScheduleTotals.svelte';

	let { schedule, zjazd }: { schedule: Schedule; zjazd: boolean } = $props();
</script>

<ScheduleTotals {schedule} {zjazd} />
<div class="scroll">
	<table>
		<thead>
			<tr>
				<th>{t('calendar.colPeriod')}</th>
				<th>{t('calendar.colDates')}</th>
				<th>{t('calendar.colLessons')}</th>
			</tr>
		</thead>
		<tbody>
			{#each schedule.periods as p (p.kind + p.index)}
				<tr>
					<td>{periodLabel(p)}</td>
					<td>{dateRange(p.start, p.end)}</td>
					<td>{p.slots.length}</td>
				</tr>
			{/each}
		</tbody>
	</table>
</div>

<style>
	.scroll { max-height: 24rem; overflow-y: auto; }
	table { width: 100%; border-collapse: collapse; font-size: 0.9rem; }
	th { text-align: left; color: var(--muted); font-weight: 500; }
	th, td { padding: 0.35rem 0.5rem; border-bottom: 1px solid var(--border); }
</style>
