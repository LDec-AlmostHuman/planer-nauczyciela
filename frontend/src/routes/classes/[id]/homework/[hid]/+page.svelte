<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { api } from '#lib/api.ts';
	import HomeworkReview from '#lib/components/homework/HomeworkReview.svelte';
	import HomeworkSettings from '#lib/components/homework/HomeworkSettings.svelte';
	import HomeworkVersions from '#lib/components/homework/HomeworkVersions.svelte';
	import TaskEditor from '#lib/components/homework/TaskEditor.svelte';
	import { errorText } from '#lib/errors.ts';
	import { features } from '#lib/features.svelte.ts';
	import {
		addTask,
		defaultWindow,
		fromLocalInput,
		homeworkStatus,
		maxPoints,
		moveTask,
		removeTask,
		toLocalInput,
		type HomeworkView,
		type HwKeyItem,
		type HwKeyVariant,
		type HwTask,
		type HwVariant
	} from '#lib/homework.ts';
	import { fmtStamp, t, type TKey } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';

	/**
	 * Phase 23 Stage 2, step H3: one homework of a class - the teacher checks and corrects the
	 * tasks and the key (only until a pupil starts), sets the window, the time limit and paste
	 * blocking, then "Zadaj". Groups A and B (a kartkówka, a sprawdzian) by register number.
	 * Step H5: once given, a second tab has the pupils' work (`HomeworkReview`) - opened first when
	 * someone has started; it stays mounted while hidden, so a grade being written is not lost.
	 * Stage 3, step A5: with "Dostosuj do uczniów" the pupils' versions stand below the settings.
	 */
	const classId = $derived(page.params.id ?? '');
	const hid = $derived(page.params.hid ?? '');

	let hw = $state<HomeworkView | null>(null);
	let className = $state('');
	let title = $state('');
	let intro = $state('');
	let variants = $state<HwVariant[]>([]);
	let key = $state<HwKeyVariant[]>([]);
	let opens = $state('');
	let closes = $state('');
	let minutes = $state<number | null>(null);
	let blockPaste = $state(true);
	let adapt = $state(false);
	let extraMinutes = $state<number | null>(null);
	/** Pupils with a profile who would get the class's tasks now. */
	let without = $state(0);
	let saved = $state('');
	let busy = $state(false);
	let error = $state('');
	let note = $state('');
	let tab = $state<'work' | 'content'>('content');
	let workCount = $state<number | null>(null);

	const snapshot = () => JSON.stringify([title, intro, variants, key, opens, closes, minutes, blockPaste, adapt, extraMinutes]);
	const dirty = $derived(hw !== null && snapshot() !== saved);
	const status = $derived(hw ? homeworkStatus(hw, new Date()) : 'draft');
	const url = $derived(`/api/classes/${classId}/homework/${hid}`);

	function load(v: HomeworkView) {
		hw = v;
		title = v.title;
		intro = v.intro;
		variants = v.variants;
		key = v.key;
		const w = defaultWindow(new Date());
		opens = toLocalInput(v.opens_at) || w.opens;
		closes = toLocalInput(v.closes_at) || w.closes;
		minutes = v.minutes;
		blockPaste = v.block_paste;
		adapt = v.adapt;
		extraMinutes = v.extra_minutes;
		saved = v.opens_at && v.closes_at ? snapshot() : '';
	}

	async function run(f: () => Promise<HomeworkView | null>, done = '') {
		busy = true;
		error = '';
		note = '';
		try {
			const v = await f();
			if (v) load(v);
			note = done;
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}

	const body = () => ({
		title,
		intro,
		variants,
		key,
		scale: hw?.scale ?? [],
		opens_at: fromLocalInput(opens),
		closes_at: fromLocalInput(closes),
		minutes,
		block_paste: blockPaste,
		adapt,
		extra_minutes: extraMinutes
	});

	const save = () => run(() => api<HomeworkView>('PUT', url, body()), t('homework.saved'));

	function give() {
		if (dirty) {
			error = t('homework.unsaved');
			return;
		}
		const from = fmtStamp(fromLocalInput(opens));
		const until = fmtStamp(fromLocalInput(closes));
		const ask = t('homework.giveConfirm', { from, to: until });
		const warn = features.adaptation && hw?.adapt && without ? `${t('homework.giveWithout', { n: without })}\n\n` : '';
		if (confirm(warn + ask)) run(() => api<HomeworkView>('POST', `${url}/give`));
	}

	const takeBack = () => run(() => api<HomeworkView>('DELETE', `${url}/give`));

	async function remove() {
		if (!confirm(t('homework.deleteHwConfirm'))) return;
		await run(async () => {
			await api('DELETE', url);
			await goto(to(`/classes/${classId}`));
			return null;
		});
	}

	function setGroup(vi: number, [v, k]: [HwVariant, HwKeyVariant]) {
		variants = variants.map((x, i) => (i === vi ? v : x));
		key = key.map((x, i) => (i === vi ? k : x));
	}

	function setTask(vi: number, task: HwTask, item: HwKeyItem) {
		const v = variants[vi];
		const k = key[vi];
		setGroup(vi, [
			{ ...v, tasks: v.tasks.map((x) => (x.n === task.n ? task : x)) },
			{ ...k, items: k.items.map((x) => (x.n === item.n ? item : x)) }
		]);
	}

	onMount(async () => {
		await run(async () => {
			const [v, c] = await Promise.all([api<HomeworkView>('GET', url), api<{ name: string }>('GET', `/api/classes/${classId}`)]);
			className = c.name;
			return v;
		});
		if (hw?.given_at && hw.started > 0) tab = 'work';
	});
</script>

<svelte:head><title>{hw ? hw.title : t('homework.cardTitle')}</title></svelte:head>

<main class="page stack hw-editor">
	<a class="back" href={to(`/classes/${classId}`)}>← {t('homework.back', { name: className })}</a>
	{#if hw}
		<header>
			<p class="kicker">{t(`homework.kind_${hw.source}` as TKey)} · {t(`homework.status_${status}` as TKey, { date: fmtStamp(status === 'waiting' ? hw.opens_at : hw.closes_at) })}</p>
			<h1>{hw.title}</h1>
		</header>
		{#if hw.given_at}
			<div class="tabs" role="tablist">
				<button type="button" role="tab" aria-selected={tab === 'work'} class:on={tab === 'work'} onclick={() => (tab = 'work')}>
					{t('homework.tabWork', { n: workCount ?? hw.started })}
				</button>
				<button type="button" role="tab" aria-selected={tab === 'content'} class:on={tab === 'content'} onclick={() => (tab = 'content')}>
					{t('homework.tabContent')}
				</button>
			</div>
			<div role="tabpanel" hidden={tab !== 'work'}>
				<HomeworkReview {classId} {hid} {hw} oncount={(n) => (workCount = n)} />
			</div>
		{/if}
		{#if !hw.given_at || tab === 'content'}
		{#if hw.locked}<p class="notice warn">{t('homework.lockedNote')}</p>{/if}
		<section class="card about">
			<label>
				<span>{t('homework.titleLabel')}</span>
				<input bind:value={title} maxlength="200" />
			</label>
			<label>
				<span>{t('homework.introLabel')}</span>
				<textarea rows="2" bind:value={intro} disabled={hw.locked}></textarea>
			</label>
		</section>
		<HomeworkSettings bind:opens bind:closes bind:minutes bind:blockPaste bind:adapt bind:extraMinutes />
		{#if features.adaptation && hw.adapt && adapt}<HomeworkVersions {classId} {hw} {dirty} bind:without />{/if}
		{#each variants as v, vi (v.name)}
			<section class="card group" aria-label={t('homework.group', { name: v.name })}>
				<div class="group-head">
					<h2>{variants.length > 1 ? t('homework.group', { name: v.name }) : t('homework.tasksTitle')}</h2>
					<span class="muted">{t('homework.maxPoints', { n: maxPoints(v.tasks) })}</span>
				</div>
				{#if variants.length > 1 && vi === 0}<small class="muted">{t('homework.groupsHint')}</small>{/if}
				{#each v.tasks as task, ti (task.n)}
					<TaskEditor
						{task}
						item={key[vi]?.items.find((i) => i.n === task.n) ?? { n: task.n, answer: '', correct: null }}
						group={v.name}
						locked={hw.locked}
						first={ti === 0}
						last={ti === v.tasks.length - 1}
						onchange={(nt, ni) => setTask(vi, nt, ni)}
						onmove={(by) => setGroup(vi, moveTask(v, key[vi], task.n, by))}
						onremove={() => setGroup(vi, removeTask(v, key[vi], task.n))}
					/>
				{/each}
				{#if !hw.locked}
					<div><button type="button" class="btn secondary" onclick={() => setGroup(vi, addTask(v, key[vi]))}>{t('homework.addTask')}</button></div>
				{/if}
			</section>
		{/each}
		<div class="bar">
			{#if error}<p class="notice error" role="alert">{error}</p>{/if}
			{#if note}<p class="notice ok" role="status">{note}</p>{/if}
			<div class="actions">
				<button type="button" class="btn" disabled={busy || !dirty} onclick={save}>{t('homework.save')}</button>
				{#if hw.given_at}
					{#if !hw.locked}<button type="button" class="btn secondary" disabled={busy} onclick={takeBack}>{t('homework.takeBack')}</button>{/if}
				{:else}
					<button type="button" class="btn" disabled={busy} onclick={give}>{t('homework.give')}</button>
				{/if}
				<button type="button" class="btn secondary" disabled={busy} onclick={remove}>{t('homework.deleteHw')}</button>
			</div>
		</div>
		{/if}
	{:else if error}
		<p class="notice error" role="alert">{error}</p>
	{:else}
		<p class="muted">{t('common.loading')}</p>
	{/if}
</main>

<style>
	.hw-editor { max-width: 52rem; }
	.back { justify-self: start; }
	header { display: grid; gap: 0.25rem; }
	header h1, .kicker { margin: 0; }
	.kicker { color: var(--accent); font-weight: 600; font-size: 0.92rem; }
	.about, .group { display: grid; gap: 0.7rem; }
	.about label { display: grid; gap: 0.25rem; }
	.about label span { font-weight: 600; font-size: 0.92rem; }
	.group-head { display: flex; justify-content: space-between; align-items: baseline; gap: 0.5rem; flex-wrap: wrap; }
	.group h2 { margin: 0; }
	.bar { position: sticky; bottom: 0; display: grid; gap: 0.5rem; padding: 0.7rem 0; background: var(--bg); border-top: 1px solid var(--border); }
	.bar p { margin: 0; }
	.actions { display: flex; gap: 0.5rem; flex-wrap: wrap; }
	.tabs { display: flex; gap: 0.4rem; flex-wrap: wrap; border-bottom: 1px solid var(--border); }
	.tabs button {
		font: inherit; color: var(--muted); background: none; cursor: pointer;
		padding: 0.5rem 0.9rem; border: 1px solid transparent; border-bottom: none; border-radius: 8px 8px 0 0; margin-bottom: -1px;
	}
	.tabs button.on { color: var(--accent); font-weight: 600; background: var(--surface); border-color: var(--border); }
	.tabs button:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
</style>
