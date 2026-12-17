<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { CalendarInput } from '#lib/types.ts';
	import WeeklyPattern from './WeeklyPattern.svelte';
	import ZjazdPattern from './ZjazdPattern.svelte';

	let { calendar = $bindable() }: { calendar: CalendarInput } = $props();
</script>

<div class="grid">
	<div class="field">
		<label for="cal-start">{t('calendar.start')}</label>
		<input id="cal-start" type="date" bind:value={calendar.start} required />
	</div>
	<div class="field">
		<label for="cal-end">{t('calendar.end')}</label>
		<input id="cal-end" type="date" bind:value={calendar.end} min={calendar.start} required />
	</div>
</div>
{#if calendar.pattern.type === 'weekly'}
	<WeeklyPattern bind:days={calendar.pattern.per_weekday} />
{:else}
	<h2>{t('calendar.zjazdTitle')}</h2>
	<ZjazdPattern bind:sessions={calendar.pattern.sessions} />
{/if}

<style>
	.grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 0 1rem; }
</style>
