<script lang="ts">
	import type { HwTask } from '#lib/homework.ts';
	import { t } from '#lib/i18n/translations.ts';

	/**
	 * Phase 23 Stage 2, step H4: one task of a homework as the pupil answers it - an open answer,
	 * a choice, a calculation's result, or an example to read with its steps; hints behind
	 * "Podpowiedź". Returned work shows the automatic check, the points and the teacher's note.
	 */
	let {
		task,
		answer,
		readonly,
		result = null,
		onanswer
	}: {
		task: HwTask;
		answer: string | number | undefined;
		readonly: boolean;
		result?: { right: boolean | null; points: number | null; note: string } | null;
		onanswer: (value: string | number) => void;
	} = $props();

	const letter = (i: number) => String.fromCharCode(97 + i);
	const id = $derived(`task-${task.n}`);
</script>

<article class="task" class:example={task.kind === 'example'} aria-labelledby={id}>
	<header>
		<h3 id={id}>{task.kind === 'example' ? t('homework.example') : t('homework.task', { n: task.n })}</h3>
		{#if task.points}<span class="pts">{t('homework.taskPoints', { n: task.points })}</span>{/if}
	</header>
	<p class="text">{task.text}</p>
	{#if task.steps?.length}
		<ol class="steps">{#each task.steps as s, i (i)}<li>{s}</li>{/each}</ol>
	{/if}
	{#if task.hints?.length && !readonly}
		<details class="hints">
			<summary>{t('homework.hintShow')}</summary>
			<ul>{#each task.hints as h, i (i)}<li>{h}</li>{/each}</ul>
		</details>
	{/if}
	{#if task.kind === 'choice'}
		<div class="options" role="radiogroup" aria-labelledby={id}>
			{#each task.options ?? [] as o, i (i)}
				<label class:picked={answer === i}>
					<input type="radio" name={id} checked={answer === i} disabled={readonly} onchange={() => onanswer(i)} />
					<span class="letter">{letter(i)})</span>
					<span>{o}</span>
				</label>
			{/each}
		</div>
	{:else if task.kind === 'calc'}
		<input
			class="calc"
			inputmode="decimal"
			autocomplete="off"
			aria-labelledby={id}
			placeholder={t('homework.calcPlaceholder')}
			value={answer ?? ''}
			readonly={readonly}
			oninput={(e) => onanswer(e.currentTarget.value)}
		/>
	{:else if task.kind === 'open'}
		<textarea
			rows="5"
			aria-labelledby={id}
			placeholder={t('homework.answerPlaceholder')}
			value={answer ?? ''}
			readonly={readonly}
			oninput={(e) => onanswer(e.currentTarget.value)}
		></textarea>
	{/if}
	{#if result}
		<div class="result">
			{#if result.right !== null}
				<span class="chip" class:right={result.right}>{result.right ? t('homework.taskRight') : t('homework.taskWrong')}</span>
			{/if}
			{#if result.points !== null && task.points}
				<span class="chip pts">{result.points} / {t('homework.taskPoints', { n: task.points })}</span>
			{/if}
			{#if result.note}<p>{t('homework.teacherNote', { note: result.note })}</p>{/if}
		</div>
	{/if}
</article>

<style>
	.task { display: grid; gap: 0.55rem; padding: 0.9rem 1rem; border: 1px solid var(--border); border-radius: var(--radius); background: var(--surface); }
	.task.example { background: var(--accent-soft); }
	header { display: flex; justify-content: space-between; align-items: baseline; gap: 0.5rem; }
	h3 { margin: 0; font-size: 1rem; }
	.pts { color: var(--muted); font-size: 0.9rem; white-space: nowrap; }
	.text { margin: 0; white-space: pre-line; overflow-wrap: anywhere; }
	.steps, .hints ul { margin: 0; padding-left: 1.3rem; }
	.hints summary { cursor: pointer; color: var(--accent); font-weight: 600; }
	.options { display: grid; gap: 0.4rem; }
	.options label { display: flex; gap: 0.5rem; align-items: flex-start; padding: 0.5rem 0.7rem; border: 1px solid var(--border); border-radius: var(--radius); cursor: pointer; }
	.options label.picked { border-color: var(--accent); background: var(--accent-soft); }
	.letter { font-weight: 600; }
	/* Outside `.field`, so the app's field look is given here (2026-12-11: the browser's own
	   monospace and black frame showed in the pupil's answer box). */
	textarea, .calc { font: inherit; color: var(--text); background: var(--surface); border: 1px solid var(--border); border-radius: 8px; padding: 0.55rem 0.7rem; }
	textarea:focus, .calc:focus { outline: 2px solid var(--accent); outline-offset: 1px; }
	textarea[readonly], .calc[readonly] { background: var(--bg); }
	textarea { width: 100%; min-height: 6rem; resize: vertical; }
	.calc { width: 100%; max-width: 12rem; font-size: 1.05rem; }
	.result { display: flex; gap: 0.5rem; flex-wrap: wrap; align-items: center; }
	.result p { margin: 0; flex-basis: 100%; }
	.chip { font-size: 0.85rem; font-weight: 600; padding: 0.1rem 0.6rem; border-radius: 999px; border: 1px solid var(--border); background: var(--warn-bg); }
	.chip.right { background: var(--accent-soft); border-color: var(--accent); color: var(--accent); }
	.chip.pts { background: var(--surface); }
</style>
