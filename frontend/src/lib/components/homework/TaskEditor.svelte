<script lang="ts">
	import type { HwKeyItem, HwTask, TaskKind } from '#lib/homework.ts';
	import { t, type TKey } from '#lib/i18n/translations.ts';

	/**
	 * Phase 23 Stage 2, step H3: one task of a homework with its key, as the teacher checks it
	 * before "Zadaj" - kind, points, text, the options of a choice with the right one marked
	 * (checked by Planer itself), the key of an open task or a calculation. Read only once a
	 * pupil has started (`locked`).
	 */
	let {
		task,
		item,
		group,
		locked,
		first,
		last,
		onchange,
		onmove,
		onremove
	}: {
		task: HwTask;
		item: HwKeyItem;
		group: string;
		locked: boolean;
		first: boolean;
		last: boolean;
		onchange: (task: HwTask, item: HwKeyItem) => void;
		onmove: (by: -1 | 1) => void;
		onremove: () => void;
	} = $props();

	const KINDS: TaskKind[] = ['open', 'choice', 'calc', 'example'];
	const letter = (i: number) => String.fromCharCode(97 + i);
	const id = $derived(`t-${group}-${task.n}`);
	const options = $derived(task.options ?? []);

	function setKind(kind: TaskKind) {
		const opts = kind === 'choice' ? (options.length >= 2 ? options : [...options, '', ''].slice(0, Math.max(2, options.length))) : undefined;
		onchange(
			{ ...task, kind, options: opts, points: kind === 'example' ? 0 : task.points || 1 },
			{ ...item, correct: kind === 'choice' ? item.correct : null }
		);
	}

	function setOption(i: number, text: string) {
		const opts = options.map((o, j) => (j === i ? text : o));
		const answer = item.correct === i ? `${letter(i)}) ${text}` : item.answer;
		onchange({ ...task, options: opts }, { ...item, answer });
	}

	function removeOption(i: number) {
		const correct = item.correct === i ? null : item.correct !== null && item.correct > i ? item.correct - 1 : item.correct;
		onchange({ ...task, options: options.filter((_, j) => j !== i) }, { ...item, correct });
	}

	function setCorrect(i: number) {
		onchange(task, { ...item, correct: i, answer: `${letter(i)}) ${options[i] ?? ''}` });
	}
</script>

<fieldset class="task" disabled={locked}>
	<legend>{t('homework.task', { n: task.n })}</legend>
	<div class="row">
		<label class="small">
			<span>{t('homework.taskKind')}</span>
			<select value={task.kind} onchange={(e) => setKind(e.currentTarget.value as TaskKind)}>
				{#each KINDS as k (k)}<option value={k}>{t(`homework.kindt_${k}` as TKey)}</option>{/each}
			</select>
		</label>
		{#if task.kind !== 'example'}
			<label class="small">
				<span>{t('homework.points')}</span>
				<input
					type="number"
					min="0"
					max="100"
					value={task.points}
					oninput={(e) => onchange({ ...task, points: Math.max(0, Math.min(100, Number(e.currentTarget.value) || 0)) }, item)}
				/>
			</label>
		{/if}
	</div>
	<label class="text">
		<span>{t('homework.taskText')}</span>
		<textarea rows="3" value={task.text} oninput={(e) => onchange({ ...task, text: e.currentTarget.value }, item)}></textarea>
	</label>
	{#if task.steps?.length || task.hints?.length}
		<div class="extra">
			<small class="muted">{t('homework.stepsHint')}</small>
			<ul>
				{#each task.steps ?? [] as s, i (i)}<li>{s}</li>{/each}
				{#each task.hints ?? [] as h, i (`h${i}`)}<li class="hint">{h}</li>{/each}
			</ul>
		</div>
	{/if}
	{#if task.kind === 'choice'}
		<div class="options" role="radiogroup" aria-label={t('homework.options')}>
			<span class="label">{t('homework.options')}</span>
			{#each options as o, i (i)}
				<div class="option">
					<label class="correct" title={t('homework.correct')}>
						<input type="radio" name={`${id}-correct`} checked={item.correct === i} onchange={() => setCorrect(i)} />
						<span class="letter">{letter(i)})</span>
					</label>
					<input
						aria-label={t('homework.option', { letter: letter(i) })}
						value={o}
						oninput={(e) => setOption(i, e.currentTarget.value)}
					/>
					<button type="button" class="btn secondary tiny" aria-label={t('homework.removeOption')} onclick={() => removeOption(i)}>×</button>
				</div>
			{/each}
			{#if options.length < 10}
				<div><button type="button" class="btn secondary tiny" onclick={() => onchange({ ...task, options: [...options, ''] }, item)}>{t('homework.addOption')}</button></div>
			{/if}
			<small class="muted">{t('homework.keyHint_choice')}</small>
		</div>
	{:else if task.kind !== 'example'}
		<label class="text key">
			<span>{t('homework.keyAnswer')}</span>
			<textarea rows="2" value={item.answer} oninput={(e) => onchange(task, { ...item, answer: e.currentTarget.value })}></textarea>
			{#if task.kind === 'calc'}<small class="muted">{t('homework.keyHint_calc')}</small>{/if}
		</label>
	{/if}
	<div class="actions">
		<button type="button" class="btn secondary tiny" disabled={first} onclick={() => onmove(-1)}>{t('homework.moveUp')}</button>
		<button type="button" class="btn secondary tiny" disabled={last} onclick={() => onmove(1)}>{t('homework.moveDown')}</button>
		<button type="button" class="btn secondary tiny" onclick={onremove}>{t('homework.removeTask')}</button>
	</div>
</fieldset>

<style>
	.task { display: grid; gap: 0.6rem; margin: 0; padding: 0.8rem 1rem; border: 1px solid var(--border); border-radius: var(--radius); min-width: 0; }
	legend { font-weight: 650; padding: 0 0.3rem; }
	.row { display: flex; gap: 0.8rem; flex-wrap: wrap; }
	label.small, label.text { display: grid; gap: 0.25rem; }
	label > span, .label { font-weight: 600; font-size: 0.92rem; }
	label.small input { width: 6rem; }
	/* H7 (2026-12-11): the app's field look (app.css `.field`) - without it the browser's own font and black frame showed. */
	select, textarea, input:not([type='checkbox']):not([type='radio']) { font: inherit; color: var(--text); background: var(--surface); border: 1px solid var(--border); border-radius: 8px; padding: 0.45rem 0.6rem; }
	select:focus, textarea:focus, input:focus { outline: 2px solid var(--accent); outline-offset: 1px; }
	textarea { width: 100%; }
	.key textarea { background: var(--accent-soft); }
	.extra ul { margin: 0.2rem 0 0; padding-left: 1.2rem; }
	.extra .hint { font-style: italic; }
	.options { display: grid; gap: 0.35rem; }
	.option { display: flex; gap: 0.4rem; align-items: center; }
	.option > input { flex: 1; min-width: 0; }
	.correct { display: flex; gap: 0.2rem; align-items: center; cursor: pointer; }
	.letter { font-variant-numeric: tabular-nums; width: 1.4rem; }
	.actions { display: flex; gap: 0.4rem; flex-wrap: wrap; }
	.tiny { padding: 0.2rem 0.6rem; font-size: 0.86rem; }
</style>
