<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { api, ApiError } from '#lib/api.ts';
	import WorkTask from '#lib/components/pupil/work/WorkTask.svelte';
	import { errorText } from '#lib/errors.ts';
	import { fmtLeft, showClock, unanswered, type WorkView } from '#lib/homework.ts';
	import { fmtStamp, t, type TKey } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import { normalizeCode } from '#lib/pupil-class.ts';

	/**
	 * Phase 23 Stage 2, step H4: one homework on the pupil's side - "Rozpocznij" fixes the start on
	 * the server; the clock counts the server's time left; answers save themselves a moment after
	 * each change; copy and paste are off when the teacher wants it; "Oddaj" hands in, and so does
	 * the end of the time. Returned work shows the teacher's grade with each task's result.
	 */
	const code = $derived(normalizeCode(page.params.code ?? '') ?? '');
	const url = $derived(`/api/public/class/${code}/homework/${page.params.hid ?? ''}`);
	const classPage = $derived(to(`/klasa/${code}`));

	let w = $state<WorkView | null>(null);
	let answers = $state<Record<string, string | number>>({});
	let left = $state<number | null>(null);
	let saveState = $state<'idle' | 'saving' | 'saved' | 'failed'>('idle');
	let savedAt = $state('');
	let busy = $state(false);
	let error = $state('');
	let flash = $state('');
	let deadline = 0;
	let clock: ReturnType<typeof setInterval> | undefined;
	let saveTimer: ReturnType<typeof setTimeout> | undefined;
	let flashTimer: ReturnType<typeof setTimeout> | undefined;
	let dirty = false;

	const working = $derived(w?.state === 'started');
	const blocked = $derived(working && !!w?.block_paste);

	function show(v: WorkView) {
		w = v;
		answers = { ...v.answers };
		clearInterval(clock);
		left = null;
		if (v.state === 'started' && v.seconds_left !== null) {
			deadline = performance.now() + v.seconds_left * 1000;
			left = v.seconds_left;
			clock = setInterval(tick, 1000);
		}
	}

	function tick() {
		left = Math.max(0, Math.round((deadline - performance.now()) / 1000));
		if (left === 0 && working && !busy) submit(true);
	}

	async function call(method: string, path: string, body?: unknown): Promise<WorkView | null> {
		try {
			return await api<WorkView>(method, `${url}${path}`, body);
		} catch (e) {
			if (e instanceof ApiError && e.status === 401) await goto(classPage);
			else error = errorText(e);
			return null;
		}
	}

	async function save() {
		if (!working || !dirty) return;
		dirty = false;
		saveState = 'saving';
		try {
			await api('PUT', `${url}/answers`, { answers });
			saveState = 'saved';
			const d = new Date();
			savedAt = [d.getHours(), d.getMinutes(), d.getSeconds()].map((n) => String(n).padStart(2, '0')).join(':');
		} catch (e) {
			if (e instanceof ApiError && e.status === 409) {
				const v = await call('GET', '');
				if (v) show(v);
				flash = t('homework.timeOver');
				return;
			}
			dirty = true;
			saveState = 'failed';
			saveTimer = setTimeout(save, 10_000);
		}
	}

	function answer(n: number, value: string | number) {
		answers = { ...answers, [String(n)]: value };
		dirty = true;
		clearTimeout(saveTimer);
		saveTimer = setTimeout(save, 2000);
	}

	async function start() {
		if (w?.minutes && !confirm(t('homework.startConfirm'))) return;
		busy = true;
		const v = await call('POST', '/start');
		if (v) show(v);
		busy = false;
	}

	async function submit(timeUp = false) {
		if (!w?.tasks) return;
		if (!timeUp) {
			const missing = unanswered(w.tasks, answers);
			const ask = missing.length ? t('homework.submitMissing', { list: missing.join(', ') }) : t('homework.submitConfirm');
			if (!confirm(ask)) return;
		}
		busy = true;
		clearTimeout(saveTimer);
		const v = await call('POST', '/submit', { answers });
		if (v) {
			show(v);
			if (timeUp) flash = t('homework.timeOver');
		}
		busy = false;
	}

	/** Copy, cut, paste, dropping text and the context menu are off while working, if the teacher wants. */
	function guard(e: Event) {
		if (!blocked) return;
		e.preventDefault();
		flash = t('homework.pasteBlocked');
		clearTimeout(flashTimer);
		flashTimer = setTimeout(() => (flash = ''), 3000);
	}

	function result(n: number) {
		const r = w?.returned;
		if (!r) return null;
		const auto = r.checked.find((c) => c.n === n);
		const given = r.points[String(n)];
		return { right: auto?.right ?? null, points: given ?? auto?.points ?? null, note: r.notes[String(n)] ?? '' };
	}

	const total = $derived.by(() => {
		const r = w?.returned;
		if (!r) return null;
		if (r.total !== null) return r.total;
		return (w?.tasks ?? []).reduce((s, task) => s + (result(task.n)?.points ?? 0), 0);
	});

	onMount(async () => {
		const v = await call('GET', '');
		if (v) show(v);
	});

	onDestroy(() => {
		clearInterval(clock);
		clearTimeout(saveTimer);
		clearTimeout(flashTimer);
		if (dirty) save();
	});
</script>

<svelte:head><title>{w ? w.title : t('homework.title')}</title></svelte:head>

<main class="page stack pupil-work">
	<a class="back" href={classPage}>← {t('homework.backToClass')}</a>
	{#if w}
		<header>
			<p class="kicker">{t(`homework.kind_${w.source}` as TKey)}{w.variant && w.tasks ? ` · ${t('homework.group', { name: w.variant })}` : ''}</p>
			<h1>{w.title}</h1>
		</header>
		{#if w.intro}<p class="intro">{w.intro}</p>{/if}
		{#if flash}<p class="notice warn" role="status">{flash}</p>{/if}
		{#if error}<p class="notice error" role="alert">{error}</p>{/if}

		{#if w.state === 'todo'}
			<section class="card start">
				<h2>{t('homework.startTitle')}</h2>
				<p>
					{w.minutes
						? t('homework.startLimit', { n: w.minutes, date: fmtStamp(w.work_until) })
						: t('homework.startNoLimit', { date: fmtStamp(w.closes_at) })}
				</p>
				{#if w.block_paste}<p class="muted">{t('homework.startPaste')}</p>{/if}
				<div><button type="button" class="btn" disabled={busy} onclick={start}>{t('homework.start')}</button></div>
			</section>
		{:else if w.state === 'missed'}
			<p class="notice warn">{t('homework.missedNote', { date: fmtStamp(w.closes_at) })}</p>
		{/if}

		{#if w.returned}
			<section class="card returned">
				<h2>{t('homework.returnedTitle')}</h2>
				{#if w.returned.mark}<p class="mark">{t('homework.mark', { mark: w.returned.mark })}</p>{/if}
				{#if w.returned.max_points}<p>{t('homework.pointsTotal', { got: total ?? 0, max: w.returned.max_points })}</p>{/if}
				{#if w.returned.feedback}<p class="feedback">{w.returned.feedback}</p>{/if}
			</section>
		{:else if w.state === 'submitted'}
			<p class="notice ok">{t('homework.submittedNote', { date: fmtStamp(w.submitted_at) })}</p>
		{/if}

		{#if working}
			<div class="bar" role="status">
				<strong class:low={left !== null && left < 120}>
					{showClock(w.minutes, left) ? t('homework.left', { time: fmtLeft(left ?? 0) }) : t('homework.deadline', { date: fmtStamp(w.due_at) })}
				</strong>
				<small class="muted">
					{saveState === 'saving'
						? t('homework.saving')
						: saveState === 'failed'
							? t('homework.saveFailed')
							: savedAt
								? t('homework.savedAt', { time: savedAt })
								: ''}
				</small>
			</div>
		{/if}

		{#if w.tasks}
			<!-- Copy and paste are guarded here while working (`block_paste`). -->
			<div
				class="tasks"
				class:blocked
				role="group"
				aria-label={t('homework.title')}
				onpaste={guard}
				oncopy={guard}
				oncut={guard}
				ondrop={guard}
				oncontextmenu={guard}
			>
				{#each w.tasks as task (task.n)}
					<WorkTask {task} answer={answers[String(task.n)]} readonly={!working} result={result(task.n)} onanswer={(v) => answer(task.n, v)} />
				{/each}
			</div>
			{#if working}
				<div><button type="button" class="btn big" disabled={busy} onclick={() => submit()}>{t('homework.submit')}</button></div>
			{/if}
		{/if}
	{:else if error}
		<p class="notice error" role="alert">{error}</p>
	{:else}
		<p class="muted">{t('common.loading')}</p>
	{/if}
</main>

<style>
	.pupil-work { max-width: 44rem; }
	.back { justify-self: start; }
	header { display: grid; gap: 0.25rem; }
	header h1, .kicker, .intro { margin: 0; }
	h1 { overflow-wrap: anywhere; }
	.kicker { color: var(--accent); font-weight: 600; font-size: 0.92rem; }
	.intro { white-space: pre-line; }
	.start, .returned { display: grid; gap: 0.5rem; }
	.start h2, .start p, .returned h2, .returned p { margin: 0; }
	.mark { font-size: 1.3rem; font-weight: 650; }
	.feedback { white-space: pre-line; }
	.bar { position: sticky; top: 0; z-index: 2; display: flex; justify-content: space-between; align-items: center; gap: 0.6rem; flex-wrap: wrap; padding: 0.6rem 0.9rem; border: 1px solid var(--border); border-radius: var(--radius); background: var(--surface); }
	.bar strong { font-variant-numeric: tabular-nums; }
	.bar strong.low { color: var(--danger); }
	.tasks { display: grid; gap: 0.8rem; }
	.tasks.blocked :global(.text), .tasks.blocked :global(.options span) { user-select: none; -webkit-user-select: none; }
	.big { font-size: 1.05rem; padding: 0.6rem 1.6rem; }
</style>
