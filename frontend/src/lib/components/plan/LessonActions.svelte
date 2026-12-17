<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { planAction, planStore } from '#lib/plan.svelte.ts';
	import type { Lesson } from '#lib/types.ts';

	/**
	 * Phase 10 "Zmiany w planie": postpone the lesson (its slot is lost, later lessons move one slot
	 * on), add a review lesson right after it, or remove an added review. Postponing and adding use
	 * one reserve lesson, so both are disabled when no reserve is left. `form` is bindable so the
	 * card can open the review form directly when the lesson needs revisiting. Not shown in the demo.
	 */
	let {
		lesson,
		form = $bindable(null),
		onfail
	}: { lesson: Lesson; form?: 'postpone' | 'repeat' | null; onfail: (e: unknown) => void } = $props();

	const free = $derived(planStore.plan?.free ?? 0);
	const noReserve = $derived(!!planStore.plan && free === 0);
	const done = $derived(lesson.status === 'done');
	const fid = $derived(`act-${lesson.id}`);

	let text = $state('');
	let busy = $state(false);

	function open(kind: 'postpone' | 'repeat') {
		text = '';
		form = kind;
	}

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		const kind = form;
		if (!kind) return;
		busy = true;
		const body = kind === 'postpone' ? { reason: text.trim() || null } : { topic: text.trim() || null };
		if (await planAction('POST', `/api/lessons/${lesson.id}/${kind}`, body, onfail)) form = null;
		busy = false;
	}

	async function remove() {
		if (!confirm(t('plan.confirmRemoveRepeat'))) return;
		busy = true;
		await planAction('DELETE', `/api/lessons/${lesson.id}`, undefined, onfail);
		busy = false;
	}
</script>

<details>
	<summary class="muted">{t('plan.actionsMenu')}</summary>
	<div class="row">
		<!-- Phase 22 (C2): postponing loses a dated slot - not in a plan without a timetable. -->
		{#if planStore.plan?.dated !== false}
			<button
				type="button"
				class="btn secondary"
				onclick={() => open('postpone')}
				disabled={busy || noReserve || done}
				title={done ? t('plan.doneHint') : noReserve ? t('plan.noReserveHint') : undefined}
			>
				{t('plan.postpone')}
			</button>
		{/if}
		<button
			type="button"
			class="btn secondary"
			onclick={() => open('repeat')}
			disabled={busy || noReserve}
			title={noReserve ? t('plan.noReserveHint') : undefined}
		>
			{t('plan.repeat')}
		</button>
		{#if lesson.added}
			<button type="button" class="btn secondary" onclick={remove} disabled={busy}>{t('plan.removeRepeat')}</button>
		{/if}
	</div>
	{#if noReserve}
		<p class="muted">{t('plan.noReserveHint')}</p>
	{:else if done}
		<p class="muted">{t('plan.doneHint')}</p>
	{/if}
</details>

{#if form}
	<form class="notice" onsubmit={submit}>
		<p>{t(form === 'postpone' ? 'plan.postponeLead' : 'plan.repeatLead', { free })}</p>
		{#if noReserve}
			<p class="muted">{t('plan.noReserveHint')}</p>
		{/if}
		<div class="field">
			<label for="{fid}-text">{t(form === 'postpone' ? 'plan.reason' : 'plan.repeatTopic')}</label>
			<input
				id="{fid}-text"
				bind:value={text}
				maxlength="300"
				placeholder={form === 'postpone' ? t('plan.reasonHint') : undefined}
			/>
		</div>
		<div class="row">
			<button type="submit" class="btn" disabled={busy || noReserve || (form === 'postpone' && done)}>
				{t(form === 'postpone' ? 'plan.postponeConfirm' : 'plan.repeatConfirm')}
			</button>
			<button type="button" class="btn secondary" onclick={() => (form = null)} disabled={busy}>{t('common.cancel')}</button>
		</div>
	</form>
{/if}

<style>
	details { margin: 0.35rem 0 0; }
	summary { cursor: pointer; font-size: 0.9rem; }
	.row { display: flex; flex-wrap: wrap; gap: 0.4rem; margin: 0.4rem 0; }
	.row .btn { padding: 0.25rem 0.75rem; }
	form { margin-top: 0.5rem; }
	p { margin: 0 0 0.4rem; }
</style>
