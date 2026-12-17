<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { label } from '#lib/studio.ts';
	import { itemAnchor } from '#lib/studio-items.ts';
	import type { TaskKind, WorksheetTask } from '#lib/studio-types.ts';
	import ItemTools from '../item/ItemTools.svelte';
	import TextList from './TextList.svelte';

	/**
	 * Tasks of the worksheet or of the adapted version. Phase 22 (the pilot teacher's worksheet): grouped by
	 * their parts A, B and C with minutes and points and the total; older worksheets without parts
	 * stay grouped as worked example, guided task, independent task. Tasks keep their position as
	 * number and item path (Phase 09), so "Karta pracy, zadanie 2" in checks and links matches.
	 */
	let { kind, tasks }: { kind: 'worksheet' | 'adapted'; tasks: WorksheetTask[] } = $props();

	const KINDS: TaskKind[] = ['worked', 'guided', 'independent'];
	const PARTS = ['A', 'B', 'C', ''] as const;
	const numbered = $derived(tasks.map((task, index) => ({ task, index })));
	const byPart = $derived(tasks.some((x) => x.part));
	const groups = $derived(
		byPart
			? PARTS.map((p) => ({ key: p, title: t(`studio.part_${p}`), tasks: numbered.filter((x) => (x.task.part ?? '') === p) }))
			: KINDS.map((k) => ({ key: k, title: label('task', k), tasks: numbered.filter((x) => x.task.kind === k) }))
	);
	const total = $derived(tasks.reduce((n, x) => n + (x.points ?? 0), 0));

	function meta(task: WorksheetTask): string {
		const bits: string[] = [];
		if (byPart) bits.push(label('task', task.kind));
		if (task.minutes) bits.push(t('studio.taskMin', { n: task.minutes }));
		if (task.points) bits.push(t('studio.testPoints', { n: task.points }));
		return bits.join(' · ');
	}
</script>

{#each groups.filter((g) => g.tasks.length) as g (g.key)}
	<section>
		<h4>{g.title}</h4>
		<ol>
			{#each g.tasks as { task, index } (index)}
				<li value={index + 1} id={itemAnchor(kind, `/tasks/${index}`)}>
					{#if meta(task)}<p class="muted meta">{meta(task)}</p>{/if}
					<p class="text">{task.instruction}</p>
					<TextList title={t('studio.taskSteps')} items={task.steps} small />
					<TextList title={t('studio.taskHints')} items={task.hints} small />
					{#if task.lines}<p class="muted">{t('studio.answerLines', { n: task.lines })}</p>{/if}
					<details>
						<summary class="muted">{t('studio.answer')}</summary>
						<p class="text">{task.answer}</p>
					</details>
					<ItemTools path="/tasks/{index}" />
				</li>
			{/each}
		</ol>
	</section>
{/each}
{#if total}<p class="total">{t('studio.totalPoints', { n: total })}</p>{/if}

<style>
	section { margin-bottom: 1rem; }
	h4 { font-size: 0.95rem; margin: 0.75rem 0 0.35rem; }
	ol { margin: 0; padding-left: 1.25rem; display: grid; gap: 0.6rem; }
	p { margin: 0 0 0.25rem; }
	.meta { font-size: 0.85rem; }
	.text { white-space: pre-line; }
	.total { font-weight: 600; }
	summary { cursor: pointer; font-size: 0.9rem; }
</style>
