<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { label } from '#lib/studio.ts';
	import { KEY_SOURCES } from '#lib/studio-kinds.ts';
	import { correctOption } from '#lib/studio-full-pack-types.ts';
	import type {
		AdaptedContent,
		ExamplesContent,
		ExitTicketContent,
		Material,
		MaterialKind,
		QuizContent,
		TestContent,
		WorksheetContent,
		WorksheetTask
	} from '#lib/studio-types.ts';
	import TestScale from './TestScale.svelte';

	/**
	 * Phase 21 (the pilot teacher: "Klucz odpowiedzi"): every answer of the pack in one place, built from the
	 * materials of the chosen pack - never stored, so it always matches them (the DOCX is built
	 * the same way on download). Phase 22: the worksheet's points and total, the case study, the
	 * adapted version's tasks and the review's check question.
	 */
	let { materials, scope }: { materials: Material[]; scope: MaterialKind[] } = $props();

	const get = (k: MaterialKind) => (scope.includes(k) ? materials.find((m) => m.kind === k)?.content : undefined);
	const taskLists = $derived(
		(['worksheet', 'adapted'] as const).flatMap((k) => {
			const c = get(k) as WorksheetContent | AdaptedContent | undefined;
			return c ? [{ kind: k, title: c.title, tasks: c.tasks }] : [];
		})
	);
	const examples = $derived(get('examples') as ExamplesContent | undefined);
	const check = $derived((get('exit_ticket') as ExitTicketContent | undefined)?.check ?? null);
	const groups = $derived(
		(['quiz', 'test'] as const).flatMap((k) => {
			const c = get(k) as QuizContent | TestContent | undefined;
			return c ? [{ kind: k, content: c }] : [];
		})
	);
	const empty = $derived(!KEY_SOURCES.some((k) => get(k)));
	const total = (tasks: WorksheetTask[]) => tasks.reduce((n, x) => n + (x.points ?? 0), 0);
	const letter = (i: number | null) => (i === null ? '' : `${String.fromCharCode(97 + i)}) `);
</script>

{#if empty}
	<p class="notice warn">{t('studio.keyEmpty')}</p>
{:else}
	<p class="muted">{t('studio.keyLead')}</p>
	{#each taskLists as l (l.kind)}
		<section>
			<h4>{label('kind', l.kind)}: {l.title}</h4>
			<ol>
				{#each l.tasks as task, i (i)}
					<li class="text">{task.answer}{#if task.points} <span class="muted">{t('studio.points', { n: task.points })}</span>{/if}</li>
				{/each}
			</ol>
			{#if total(l.tasks)}<p><strong>{t('studio.totalPoints', { n: total(l.tasks) })}</strong></p>{/if}
		</section>
	{/each}
	{#if examples}
		<section>
			<h4>{t('studio.keyCase', { title: examples.case_study.title })}</h4>
			<ol>
				{#each examples.case_study.questions as q, i (i)}
					<li><span class="muted">{q.text}</span><br /><span class="text">{q.answer}</span></li>
				{/each}
			</ol>
		</section>
	{/if}
	{#if check}
		<section>
			<h4>{t('studio.keyCheck')}</h4>
			<p>{check.text}</p>
			<p><strong>{letter(correctOption(check))}{check.options[correctOption(check) ?? -1] ?? check.answer}</strong></p>
			{#if check.feedback}<p class="muted">{check.feedback}</p>{/if}
		</section>
	{/if}
	{#each groups as g (g.kind)}
		<section>
			<h4>{label('kind', g.kind)}: {g.content.title}</h4>
			<div class="variants">
				{#each g.content.variants as v (v.name)}
					<div>
						<h5>{t('studio.quizVariant', { name: v.name })}</h5>
						<ol>
							{#each v.questions as q, i (i)}
								<li class="text">{q.answer} <span class="muted">{t('studio.points', { n: q.points })}</span></li>
							{/each}
						</ol>
					</div>
				{/each}
			</div>
			{#if 'grading' in g.content && g.content.grading}
				<p class="text"><strong>{t('studio.grading')}:</strong> {g.content.grading}</p>
			{/if}
			{#if 'scale' in g.content}<TestScale content={g.content} />{/if}
		</section>
	{/each}
{/if}

<style>
	section { margin-bottom: 1rem; }
	h4 { font-size: 0.95rem; margin: 0.75rem 0 0.35rem; }
	h5 { font-size: 0.9rem; margin: 0 0 0.3rem; }
	ol { margin: 0 0 0.5rem; padding-left: 1.25rem; display: grid; gap: 0.3rem; }
	p { margin: 0 0 0.3rem; }
	.variants { display: grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); gap: 1rem; }
	.text { white-space: pre-line; }
</style>
