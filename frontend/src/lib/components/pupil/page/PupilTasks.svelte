<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { taskLayout } from '#lib/pupil-page.ts';
	import type { WorksheetTask } from '#lib/studio-types.ts';

	/**
	 * Phase 22 (D2): worksheet tasks as the pupils' sheet prints them (`docx_sheets::tasks`): in
	 * their order and numbering, a heading when the part (A, B, C) changes, minutes and points,
	 * the steps and the hints by kind, lines to write on - never the answer. The name line is
	 * printed only. Phase 23: `stepByStep` (the pupil's "Instrukcje krok po kroku") shows the
	 * steps of independent tasks too.
	 */
	let {
		title = '',
		tasks,
		nameLine = true,
		stepByStep = false
	}: { title?: string; tasks: WorksheetTask[]; nameLine?: boolean; stepByStep?: boolean } = $props();

	type Part = NonNullable<WorksheetTask['part']>;
	/** Runs of tasks in the same part, each under its heading (older worksheets have no parts). */
	const groups = $derived(
		tasks.reduce<{ part: Part; items: { task: WorksheetTask; n: number }[] }[]>((out, task, i) => {
			const part = task.part ?? '';
			const last = out[out.length - 1];
			if (last && last.part === part) last.items.push({ task, n: i + 1 });
			else out.push({ part, items: [{ task, n: i + 1 }] });
			return out;
		}, [])
	);
	const total = $derived(tasks.reduce((n, x) => n + (x.points ?? 0), 0));

	function head(task: WorksheetTask, n: number): string {
		const bits: string[] = [];
		if (task.minutes) bits.push(t('pupilPage.minutes', { n: task.minutes }));
		if (task.points) bits.push(t('pupilPage.points', { n: task.points }));
		const name = `${n}. ${t(`pupilPage.task_${task.kind}`)}`;
		return bits.length ? `${name} (${bits.join(', ')})` : name;
	}
</script>

{#if title}<h3>{title}</h3>{/if}
{#if nameLine}<p class="pp-name">{t('pupilPage.nameLine')}</p>{/if}
{#each groups as g, gi (gi)}
	{#if g.part}<h3>{t(`pupilPage.part_${g.part}`)}</h3>{/if}
	<ol class="pp-tasks">
		{#each g.items as { task, n } (n)}
			{@const layout = taskLayout(task.kind, task.lines)}
			<li class="pp-task">
				<p class="pp-task-head">{head(task, n)}</p>
				<p class="pp-text">{task.instruction}</p>
				{#if (layout.steps || stepByStep) && task.steps?.length}
					<ol>
						{#each task.steps as s, i (i)}<li class="pp-text">{s}</li>{/each}
					</ol>
				{/if}
				{#if layout.hints && task.hints?.length}
					<p class="pp-hint">{t('pupilPage.hint', { text: task.hints.join('; ') })}</p>
				{/if}
				{#if layout.lines}<div class="pp-lines" style="--n: {layout.lines}" aria-hidden="true"></div>{/if}
			</li>
		{/each}
	</ol>
{/each}
{#if total}<p class="pp-total">{t('pupilPage.total', { n: total })}</p>{/if}
