<script lang="ts">
	import { onMount } from 'svelte';
	import { api, apiUpload } from '#lib/api.ts';
	import { errorText } from '#lib/errors.ts';
	import { features } from '#lib/features.svelte.ts';
	import type { HomeworkPack, HomeworkView } from '#lib/homework.ts';
	import { t, type TKey } from '#lib/i18n/translations.ts';

	/**
	 * Phase 23 Stage 2, step H3 (the user, 2026-12-11: "From pack + Wczytaj egzamin"): a new
	 * homework of the class - a ready pack's karta pracy (all or part C), kartkówka or sprawdzian,
	 * or an exam pasted or read from a file. It becomes a draft the teacher checks (`oncreated`).
	 */
	let { classId, oncreated }: { classId: string; oncreated: (h: HomeworkView) => void } = $props();

	type From = 'pack' | 'exam';
	let from = $state<From>('pack');
	let packs = $state<HomeworkPack[] | null>(null);
	let designId = $state('');
	let choice = $state('');
	let title = $state('');
	let text = $state('');
	/** Step A5: the pupils' own versions and more time (checked before "Zadaj"). */
	let adapt = $state(false);
	let busy = $state(false);
	let error = $state('');

	const pack = $derived(packs?.find((p) => p.design_id === designId) ?? null);
	/** What the chosen pack offers: `worksheet`, `worksheet_c`, `quiz`, `test`. */
	const choices = $derived(
		pack ? pack.kinds.flatMap((k) => (k === 'worksheet' && pack.part_c ? ['worksheet', 'worksheet_c'] : [k])) : []
	);
	$effect(() => {
		if (!choices.includes(choice)) choice = choices[0] ?? '';
	});

	async function readFile(e: Event) {
		const input = e.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		if (!file) return;
		busy = true;
		error = '';
		try {
			const form = new FormData();
			form.append('file', file);
			const r = await apiUpload<{ text: string }>(`/api/classes/${classId}/homework/exam-text`, form);
			text = r.text;
			if (!title) title = file.name.replace(/\.[^.]+$/, '');
		} catch (err) {
			error = errorText(err);
		} finally {
			busy = false;
			input.value = '';
		}
	}

	async function create(e: SubmitEvent) {
		e.preventDefault();
		const body =
			from === 'pack'
				? { from, design_id: designId, kind: choice.replace('_c', ''), part_c_only: choice === 'worksheet_c', adapt }
				: { from, text, title, adapt };
		busy = true;
		error = '';
		try {
			oncreated(await api<HomeworkView>('POST', `/api/classes/${classId}/homework`, body));
		} catch (err) {
			error = errorText(err);
		} finally {
			busy = false;
		}
	}

	onMount(async () => {
		try {
			packs = await api<HomeworkPack[]>('GET', `/api/classes/${classId}/homework/packs`);
			designId = packs[0]?.design_id ?? '';
			if (!packs.length) from = 'exam';
		} catch (err) {
			error = errorText(err);
			packs = [];
		}
	});
</script>

<form class="new" onsubmit={create}>
	<h3>{t('homework.newTitle')}</h3>
	<div class="tabs" role="radiogroup" aria-label={t('homework.newTitle')}>
		{#each ['pack', 'exam'] as const as f (f)}
			<label class:on={from === f}>
				<input type="radio" name="hw-from" value={f} bind:group={from} />
				{t(f === 'pack' ? 'homework.fromPack' : 'homework.fromExam')}
			</label>
		{/each}
	</div>
	{#if from === 'pack'}
		{#if packs && !packs.length}
			<p class="muted">{t('homework.noPacks')}</p>
		{:else if packs}
			<label class="field">
				<span>{t('homework.packLabel')}</span>
				<select bind:value={designId}>
					{#each packs as p (p.design_id)}<option value={p.design_id}>{p.topic}</option>{/each}
				</select>
			</label>
			<label class="field">
				<span>{t('homework.materialLabel')}</span>
				<select bind:value={choice}>
					{#each choices as c (c)}<option value={c}>{t(`homework.kind_${c}` as TKey)}</option>{/each}
				</select>
			</label>
		{/if}
	{:else}
		<label class="field">
			<span>{t('homework.examTitle')}</span>
			<input bind:value={title} maxlength="200" placeholder={t('homework.examTitlePlaceholder')} />
		</label>
		<label class="field">
			<span>{t('homework.examText')}</span>
			<textarea bind:value={text} rows="10" maxlength="100000"></textarea>
			<small class="muted">{t('homework.examHint')}</small>
		</label>
		<label class="file btn secondary">
			{t('homework.examFile')}
			<input type="file" accept=".docx,.pdf,.txt,.md" onchange={readFile} disabled={busy} />
		</label>
	{/if}
	{#if features.adaptation}
		<label class="check">
			<input type="checkbox" bind:checked={adapt} />
			<span>{t('homework.adapt')}</span>
		</label>
		<small class="muted">{t('homework.adaptHint')}</small>
	{/if}
	{#if error}<p class="notice error" role="alert">{error}</p>{/if}
	<div>
		<button type="submit" class="btn" disabled={busy || (from === 'pack' ? !designId || !choice : !text.trim())}>
			{t('homework.createDraft')}
		</button>
	</div>
</form>

<style>
	.new { display: grid; gap: 0.7rem; padding: 0.9rem 1rem; border: 1px solid var(--border); border-radius: var(--radius); }
	.new h3, .new p { margin: 0; }
	.tabs { display: flex; gap: 0.4rem; flex-wrap: wrap; }
	.tabs label { padding: 0.35rem 0.8rem; border: 1px solid var(--border); border-radius: 999px; cursor: pointer; }
	.tabs label.on { border-color: var(--accent); background: var(--accent-soft); color: var(--accent); font-weight: 600; }
	.tabs input { position: absolute; opacity: 0; pointer-events: none; }
	.tabs label:has(input:focus-visible) { outline: 2px solid var(--accent); outline-offset: 2px; }
	.field { display: grid; gap: 0.3rem; }
	.field > span { font-weight: 600; }
	.field select, .field input { max-width: 40rem; }
	.check { display: flex; gap: 0.5rem; align-items: center; font-weight: 600; }
	.file { justify-self: start; position: relative; overflow: hidden; }
	.file input { position: absolute; inset: 0; opacity: 0; cursor: pointer; }
</style>
