<script lang="ts">
	import { breakLabel, dateRange } from '#lib/catalog.ts';
	import { t } from '#lib/i18n/translations.ts';
	import type { Break } from '#lib/types.ts';

	let { breaks = $bindable() }: { breaks: Break[] } = $props();

	let from = $state('');
	let to = $state('');
	let label = $state('');

	function add() {
		if (!from) return;
		const b: Break = { from, to: to && to >= from ? to : from, kind: 'custom', label: label.trim() || undefined };
		breaks = [...breaks, b].sort((x, y) => x.from.localeCompare(y.from));
		from = '';
		to = '';
		label = '';
	}

	function remove(i: number) {
		breaks.splice(i, 1);
	}
</script>

{#if breaks.length === 0}
	<p class="muted">{t('calendar.breaksEmpty')}</p>
{:else}
	<ul class="list">
		{#each breaks as b, i (i)}
			<li>
				<span>{breakLabel(b)} <span class="muted">{dateRange(b.from, b.to)}</span></span>
				<button type="button" class="btn secondary" onclick={() => remove(i)}>{t('calendar.remove')}</button>
			</li>
		{/each}
	</ul>
{/if}

<h2>{t('calendar.addBreak')}</h2>
<div class="row">
	<div class="field">
		<label for="br-from">{t('calendar.from')}</label>
		<input id="br-from" type="date" bind:value={from} />
	</div>
	<div class="field">
		<label for="br-to">{t('calendar.to')}</label>
		<input id="br-to" type="date" bind:value={to} min={from} />
	</div>
	<div class="field">
		<label for="br-label">{t('calendar.label')}</label>
		<input id="br-label" bind:value={label} maxlength="80" />
	</div>
	<button type="button" class="btn secondary" onclick={add} disabled={!from}>{t('calendar.addBreak')}</button>
</div>

<style>
	.list li { align-items: center; }
	.row { display: grid; grid-template-columns: repeat(auto-fit, minmax(160px, 1fr)); gap: 0 0.75rem; align-items: end; }
	.row .btn { margin-bottom: 0.9rem; }
</style>
