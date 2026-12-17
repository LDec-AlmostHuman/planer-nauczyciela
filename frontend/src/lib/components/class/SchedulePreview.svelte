<script lang="ts">
	import { api } from '#lib/api.ts';
	import { cleanCalendar } from '#lib/classes.ts';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import type { CalendarInput, Schedule } from '#lib/types.ts';
	import PeriodTable from './PeriodTable.svelte';

	let { calendar }: { calendar: CalendarInput } = $props();

	let schedule = $state<Schedule | null>(null);
	let error = $state('');
	let seq = 0;

	// Debounced live preview: re-run ~400 ms after the last calendar change.
	$effect(() => {
		const body = cleanCalendar(calendar);
		JSON.stringify(calendar); // track every nested field
		const ready = body.start && body.end;
		const id = ++seq;
		if (!ready) {
			schedule = null;
			error = '';
			return;
		}
		const timer = setTimeout(async () => {
			try {
				const s = await api<Schedule>('POST', '/api/calendar/preview', body);
				if (id === seq) [schedule, error] = [s, ''];
			} catch (e) {
				if (id === seq) [schedule, error] = [null, errorText(e)];
			}
		}, 400);
		return () => clearTimeout(timer);
	});
</script>

<h2>{t('calendar.previewTitle')}</h2>
{#if error}
	<div class="notice error">{error}</div>
{:else if schedule}
	<PeriodTable {schedule} zjazd={calendar.pattern.type === 'zjazd'} />
{:else}
	<p class="muted">{t('calendar.previewEmpty')}</p>
{/if}
