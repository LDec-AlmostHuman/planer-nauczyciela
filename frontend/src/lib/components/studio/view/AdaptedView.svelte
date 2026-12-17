<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { AdaptedContent } from '#lib/studio-types.ts';
	import Paragraphs from './Paragraphs.svelte';
	import TaskList from './TaskList.svelte';

	/** Phase 22 (the pilot teacher's "wersja dostosowana"): the lesson's core in plain language, how to work
	 * step by step and the simpler tasks - for the whole class, no data about any pupil. */
	let { content }: { content: AdaptedContent } = $props();
</script>

<h4 class="title">{content.title}</h4>
<p class="muted">{t('studio.adaptedLead')}</p>
<div class="plain">
	{#each content.sections as s, i (i)}
		<section>
			<h4>{s.title}</h4>
			<Paragraphs text={s.text} />
			{#if s.points?.length}
				<ul>{#each s.points as p, j (j)}<li>{p}</li>{/each}</ul>
			{/if}
		</section>
	{/each}
	{#if content.steps.length}
		<h4>{t('studio.adaptedSteps')}</h4>
		<ol class="steps">{#each content.steps as s, i (i)}<li>{s}</li>{/each}</ol>
	{/if}
</div>
<h4>{t('studio.adaptedTasks')}</h4>
<TaskList kind="adapted" tasks={content.tasks} />

<style>
	.title { font-size: 1.05rem; margin: 0 0 0.35rem; }
	h4 { font-size: 0.95rem; margin: 0.75rem 0 0.35rem; }
	.plain { font-size: 1.05rem; line-height: 1.6; }
	ul, .steps { margin: 0 0 0.5rem; padding-left: 1.25rem; display: grid; gap: 0.25rem; }
</style>
