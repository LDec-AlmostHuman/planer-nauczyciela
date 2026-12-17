<script lang="ts">
	import { untrack } from 'svelte';
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';

	let {
		busy,
		initial = '',
		initialReserve = 0,
		slots,
		undated = false,
		initialHours = null,
		oncreate
	}: {
		busy: boolean;
		initial?: string;
		initialReserve?: number;
		/** Lessons in the class calendar; the reserve may take at most a quarter of them. */
		slots: number;
		/** Phase 22 (C2): the class has no timetable - the teacher gives the hours. */
		undated?: boolean;
		initialHours?: number | null;
		oncreate: (prompt: string, reserve: number, hours?: number) => Promise<boolean>;
	} = $props();

	// Private copies; later changes to `initial` / `initialReserve` are intentionally ignored.
	let prompt = $state(untrack(() => initial));
	let reserve = $state(untrack(() => initialReserve));
	let hours = $state<number | null>(untrack(() => initialHours));
	const hoursOk = $derived(!undated || (hours !== null && Number.isInteger(hours) && hours >= 1 && hours <= 400));
	const maxReserve = $derived(Math.floor((undated ? (hours ?? 0) : slots) / 4));
	const reserveOk = $derived(Number.isInteger(reserve) && reserve >= 0 && reserve <= maxReserve);

	// Phase 22 (B7): a new rozkład is written by the assistant - with a paid API key, after the tick.
	const cost = new CostGate();

	function submit(e: SubmitEvent) {
		e.preventDefault();
		if (prompt.trim() && reserveOk && hoursOk && cost.ok)
			cost.go(() => oncreate(prompt.trim(), reserve, undated && hours !== null ? hours : undefined));
	}
</script>

<p class="lead">{t('programme.lead')}</p>
<div class="notice warn">{t('programme.noStudentData')}</div>
<form onsubmit={submit}>
	<div class="field">
		<label for="pr-prompt">{t('programme.promptLabel')}</label>
		<p class="muted">{t('programme.promptGuide')}</p>
		<textarea id="pr-prompt" bind:value={prompt} maxlength="4000"></textarea>
	</div>
	{#if undated}
		<div class="field">
			<label for="pr-hours">{t('programme.hoursLabel')}</label>
			<p class="muted">{t('programme.hoursHelpUndated')}</p>
			<input id="pr-hours" class="reserve" type="number" min="1" max="400" step="1" bind:value={hours} />
		</div>
	{/if}
	<div class="field">
		<label for="pr-reserve">{t('plan.reserveLabel')}</label>
		<p class="muted">{t('plan.reserveHelp', { max: maxReserve })}</p>
		<input id="pr-reserve" class="reserve" type="number" min="0" max={maxReserve} step="1" bind:value={reserve} />
	</div>
	<div class="actions">
		<CostConfirm gate={cost} disabled={busy} />
		<button type="submit" class="btn" disabled={busy || !prompt.trim() || !reserveOk || !hoursOk || !cost.ok}>
			{t('programme.generate')}
		</button>
		<button type="button" class="btn secondary" onclick={() => (prompt = t('programme.examplePrompt'))}>
			{t('programme.example')}
		</button>
	</div>
</form>

<style>
	form { margin-top: 1rem; }
	.field p { margin: 0; }
	.field .reserve { max-width: 8rem; }
	.actions { display: flex; gap: 0.75rem; flex-wrap: wrap; align-items: center; }
</style>
