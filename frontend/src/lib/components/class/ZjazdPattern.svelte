<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';

	/** Zjazd days with their number of hours; consecutive days form one zjazd. */
	let { sessions = $bindable() }: { sessions: { date: string; hours: number }[] } = $props();

	function add() {
		const last = sessions[sessions.length - 1];
		sessions.push({ date: '', hours: last?.hours ?? 6 });
	}

	function remove(i: number) {
		sessions.splice(i, 1);
	}
</script>

<p class="muted">{t('calendar.zjazdLead')}</p>
{#each sessions as s, i (i)}
	<div class="row">
		<div class="field">
			<label for="zj-d-{i}">{t('calendar.date')}</label>
			<input id="zj-d-{i}" type="date" bind:value={s.date} />
		</div>
		<div class="field">
			<label for="zj-h-{i}">{t('calendar.hours')}</label>
			<input id="zj-h-{i}" type="number" min="0" max="12" bind:value={s.hours} />
		</div>
		<button type="button" class="btn secondary" onclick={() => remove(i)}>{t('calendar.remove')}</button>
	</div>
{/each}
<button type="button" class="btn secondary" onclick={add}>{t('calendar.addDay')}</button>

<style>
	.row { display: grid; grid-template-columns: 1fr 8rem auto; gap: 0 0.75rem; align-items: end; }
	.row .btn { margin-bottom: 0.9rem; }
</style>
