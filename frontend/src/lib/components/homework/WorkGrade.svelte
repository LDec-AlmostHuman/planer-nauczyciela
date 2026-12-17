<script lang="ts">
	import { untrack } from 'svelte';
	import { api } from '#lib/api.ts';
	import { errorText } from '#lib/errors.ts';
	import {
		answerText,
		formFrom,
		formTotal,
		gradeFor,
		keyText,
		taskPoints,
		ungraded,
		type GradeForm,
		type GradeStep,
		type HomeworkView,
		type ReviewRow
	} from '#lib/homework.ts';
	import { fmtStamp, t } from '#lib/i18n/translations.ts';
	import AiDraft from '#lib/components/ai/AiDraft.svelte';

	/**
	 * Phase 23 Stage 2, step H5: one handed-in work - each task with the pupil's answer beside the
	 * key and the automatic check, points and a note per task, the descriptive grade and the mark
	 * (the scale suggests one). Starts from the saved grade, else the assistant's draft; "Zapisz"
	 * keeps it for later, "Zwróć uczniowi" shows it to the pupil, "Cofnij zwrot" takes it back.
	 */
	let {
		row,
		hw,
		scale,
		chat,
		url,
		onsaved,
		dirty = $bindable(false)
	}: {
		row: ReviewRow;
		hw: HomeworkView;
		scale: GradeStep[];
		chat: boolean;
		url: string;
		onsaved: (r: ReviewRow) => void;
		dirty?: boolean;
	} = $props();

	// The work's grade as it opens; the list keys this form by the work's id.
	const start = untrack(() => formFrom(row));
	let form = $state<GradeForm>(start.form);
	let from = $state(start.from);
	let saved = $state(start.from === 'saved' ? JSON.stringify(start.form) : '');
	let busy = $state(false);
	let error = $state('');
	let note = $state('');

	const variant = $derived(hw.variants.find((v) => v.name === row.variant) ?? hw.variants[0]);
	const keyItems = $derived(hw.key.find((k) => k.name === row.variant)?.items ?? []);
	const tasks = $derived((row.own_tasks ?? variant?.tasks ?? []).filter((task) => task.kind !== 'example'));
	const total = $derived(formTotal(tasks, form, row.checked));
	const missing = $derived(ungraded(tasks, form, row.checked));
	// A mark from the scale only once every task has its points (before, it would undersell the work).
	const suggested = $derived(missing.length ? null : gradeFor(scale, total, row.max_points));

	$effect(() => {
		dirty = JSON.stringify(form) !== saved;
	});

	function setPoints(n: number, max: number, value: string) {
		const points = { ...form.points };
		if (value.trim() === '') delete points[String(n)];
		else points[String(n)] = Math.max(0, Math.min(max, Math.round(Number(value) || 0)));
		form.points = points;
	}

	function setNote(n: number, value: string) {
		form.notes = { ...form.notes, [String(n)]: value };
	}

	function useDraft(d: GradeForm & { mark: string | null }) {
		form = { feedback: d.feedback, mark: d.mark ?? '', notes: { ...d.notes }, points: { ...d.points } };
		from = 'draft';
		note = '';
	}

	async function send(returned: boolean) {
		if (returned && !row.returned_at) {
			const ask = missing.length ? t('homework.returnUngraded', { list: missing.join(', ') }) : t('homework.returnConfirm');
			if (!confirm(ask)) return;
		}
		busy = true;
		error = '';
		note = '';
		try {
			const r = await api<ReviewRow>('PUT', url, { ...form, returned });
			saved = JSON.stringify(form);
			from = 'saved';
			note = returned
				? row.returned_at
					? t('homework.gradeSaved')
					: t('homework.gradeReturned')
				: row.returned_at
					? t('homework.gradeTakenBack')
					: t('homework.gradeSaved');
			onsaved(r);
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}
</script>

<section class="card grade" aria-labelledby="work-title">
	<header>
		<h2 id="work-title">{t('homework.workTitle', { n: row.number })}</h2>
		<small class="muted">
			{t('homework.workMeta', { group: row.variant, date: fmtStamp(row.submitted_at) })}{row.returned_at
				? ` · ${t('homework.returnedOn', { date: fmtStamp(row.returned_at) })}`
				: ''}{row.own_tasks ? ` · ${t('homework.ownVersion')}` : ''}
		</small>
	</header>

	<AiDraft
		{url}
		{chat}
		again={from !== 'auto'}
		disabled={busy}
		labels={{ make: t('homework.aiDraft'), again: t('homework.aiAgain'), working: t('homework.aiWorking'), load: t('homework.chatLoad'), privacy: t('homework.aiPrivacy') }}
		ondraft={useDraft}
	/>
	{#if from === 'draft'}<p class="notice warn" role="status">{t('homework.fromDraft')}</p>{/if}

	{#each tasks as task (task.n)}
		{@const auto = row.checked.find((c) => c.n === task.n)}
		{@const answer = answerText(task, row.answers[String(task.n)])}
		<article class="task">
			<div class="head">
				<h3>{t('homework.task', { n: task.n })}</h3>
				<span class="muted">{t('homework.taskPoints', { n: task.points })}</span>
			</div>
			<p class="text">{task.text}</p>
			<div class="qa">
				<div>
					<span class="lbl">{t('homework.pupilAnswer')}</span>
					<p class="answer" class:none={!answer}>{answer || t('homework.noAnswer')}</p>
				</div>
				<div>
					<span class="lbl">{t('homework.keyLabel')}</span>
					<p>{keyText(task, keyItems.find((k) => k.n === task.n)) || '-'}</p>
				</div>
			</div>
			{#if auto && auto.right !== null}
				<span class="chip" class:right={auto.right}>{auto.right ? t('homework.autoRight') : t('homework.autoWrong')}</span>
			{/if}
			<div class="marks">
				<label class="field pts">
					<span>{t('homework.pointsLabel', { max: task.points })}</span>
					<input
						type="number"
						min="0"
						max={task.points}
						inputmode="numeric"
						value={taskPoints(task.n, form, row.checked) ?? ''}
						oninput={(e) => setPoints(task.n, task.points, e.currentTarget.value)}
					/>
				</label>
				<label class="field note">
					<span>{t('homework.noteLabel')}</span>
					<input maxlength="500" value={form.notes[String(task.n)] ?? ''} oninput={(e) => setNote(task.n, e.currentTarget.value)} />
				</label>
			</div>
		</article>
	{/each}

	<div class="sum">
		<strong>{t('homework.total', { got: total, max: row.max_points })}</strong>
		{#if missing.length}<small class="muted">{t('homework.ungradedNote', { list: missing.join(', ') })}</small>{/if}
	</div>
	<label class="field">
		<span>{t('homework.feedbackLabel')}</span>
		<textarea rows="4" maxlength="5000" placeholder={t('homework.feedbackPlaceholder')} bind:value={form.feedback}></textarea>
	</label>
	<div class="mark">
		<label class="field">
			<span>{t('homework.markLabel')}</span>
			<input maxlength="40" bind:value={form.mark} />
		</label>
		{#if suggested && suggested !== form.mark}
			<button type="button" class="btn secondary" onclick={() => (form.mark = suggested ?? '')}>
				{t('homework.markSuggest', { mark: suggested })} · {t('homework.markUse')}
			</button>
		{/if}
	</div>
	{#if error}<p class="notice error" role="alert">{error}</p>{/if}
	{#if note}<p class="notice ok" role="status">{note}</p>{/if}
	<div class="actions">
		<button type="button" class="btn secondary" disabled={busy} onclick={() => send(!!row.returned_at)}>{t('homework.saveGrade')}</button>
		{#if row.returned_at}
			<button type="button" class="btn secondary" disabled={busy} onclick={() => send(false)}>{t('homework.takeBackGrade')}</button>
		{:else}
			<button type="button" class="btn" disabled={busy} onclick={() => send(true)}>{t('homework.returnGrade')}</button>
		{/if}
	</div>
</section>

<style>
	.grade { display: grid; gap: 0.8rem; align-content: start; }
	header { display: grid; gap: 0.15rem; }
	header h2 { margin: 0; }
	.grade p { margin: 0; }
	.task { display: grid; gap: 0.45rem; padding: 0.8rem 0.9rem; border: 1px solid var(--border); border-radius: var(--radius); }
	.head { display: flex; justify-content: space-between; align-items: baseline; gap: 0.5rem; }
	.head h3 { margin: 0; font-size: 1rem; }
	.text { white-space: pre-line; overflow-wrap: anywhere; }
	.qa { display: grid; grid-template-columns: repeat(auto-fit, minmax(14rem, 1fr)); gap: 0.6rem; }
	.qa > div { display: grid; gap: 0.15rem; align-content: start; }
	.lbl { font-size: 0.85rem; color: var(--muted); }
	.answer { white-space: pre-line; overflow-wrap: anywhere; padding: 0.45rem 0.6rem; border-radius: 8px; background: var(--accent-soft); }
	.answer.none { background: var(--warn-bg); color: var(--muted); }
	.chip { justify-self: start; font-size: 0.85rem; font-weight: 600; padding: 0.1rem 0.6rem; border-radius: 999px; border: 1px solid var(--border); background: var(--warn-bg); }
	.chip.right { background: var(--accent-soft); border-color: var(--accent); color: var(--accent); }
	.marks { display: grid; grid-template-columns: 9rem 1fr; gap: 0.6rem; align-items: start; }
	.marks .field { margin-bottom: 0; }
	.sum { display: flex; gap: 0.6rem; align-items: baseline; flex-wrap: wrap; }
	.mark { display: flex; gap: 0.6rem; align-items: end; flex-wrap: wrap; }
	.mark .field { margin-bottom: 0; width: 12rem; }
	.actions { display: flex; gap: 0.5rem; flex-wrap: wrap; }
	@media (max-width: 560px) {
		.marks { grid-template-columns: 1fr; }
	}
</style>
