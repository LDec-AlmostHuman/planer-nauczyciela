<script lang="ts">
	import { cat } from '#lib/catalog.ts';
	import { t } from '#lib/i18n/translations.ts';

	/** Lessons per weekday, Mon..Sun. Sunday stays hidden (kept at 0). */
	let { days = $bindable() }: { days: number[] } = $props();

	const SHOWN = [0, 1, 2, 3, 4, 5];
</script>

<p class="muted">{t('calendar.weeklyTitle')}</p>
<div class="days">
	{#each SHOWN as i (i)}
		<div class="field">
			<label for="wd-{i}" title={cat('wdl', i)}>{cat('wd', i)}</label>
			<input id="wd-{i}" type="number" min="0" max="12" bind:value={days[i]} />
		</div>
	{/each}
</div>

<style>
	.days { display: grid; grid-template-columns: repeat(auto-fit, minmax(80px, 1fr)); gap: 0 0.75rem; }
</style>
