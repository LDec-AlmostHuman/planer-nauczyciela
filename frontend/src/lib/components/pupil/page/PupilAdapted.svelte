<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { AdaptedContent } from '#lib/studio-types.ts';
	import PupilNote from './PupilNote.svelte';
	import PupilTasks from './PupilTasks.svelte';

	/** Phase 22 (D2): the adapted version - the explanation in plain language, the instructions
	 * step by step and the simpler tasks (the same goals, for the whole class). Phase 23:
	 * `stepByStep` as in `PupilTasks`. */
	let { content, stepByStep = false }: { content: AdaptedContent; stepByStep?: boolean } = $props();
</script>

<PupilNote title={content.title} sections={content.sections} />
{#if content.steps.length}
	<div class="pp-block">
		<h3>{t('pupilPage.stepsTitle')}</h3>
		<ol>
			{#each content.steps as s, i (i)}<li class="pp-text">{s}</li>{/each}
		</ol>
	</div>
{/if}
{#if content.tasks.length}<PupilTasks tasks={content.tasks} {stepByStep} />{/if}
