<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { Schedule } from '#lib/types.ts';

	let { schedule, zjazd }: { schedule: Schedule; zjazd: boolean } = $props();
</script>

<p class="totals">
	<span>{t('calendar.totalSlots', { n: schedule.total_slots })}</span>
	<span>{t(zjazd ? 'calendar.teachingZjazdy' : 'calendar.teachingWeeks', { n: schedule.teaching_periods })}</span>
	<span class="muted">{t('calendar.calendarWeeks', { n: schedule.calendar_weeks })}</span>
</p>

<style>
	.totals { display: flex; flex-wrap: wrap; gap: 0.5rem 1.5rem; }
</style>
