<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { ExamplesContent } from '#lib/studio-types.ts';
	import PupilText from './PupilText.svelte';

	/** Phase 22 (D2): "Przykłady i studium przypadku" - the case study's questions without their
	 * answers (those are in the teacher's answer key). */
	let { content }: { content: ExamplesContent } = $props();
	const c = $derived(content.case_study);
	const head = $derived(c.table?.[0] ?? []);
	const rows = $derived(c.table?.slice(1) ?? []);
</script>

{#if content.title}<h3>{content.title}</h3>{/if}
{#each content.examples as e, i (i)}
	<div class="pp-card">
		<h3>{i + 1}. {e.title}</h3>
		<p><span class="pp-label">{t('pupilPage.situation')}:</span> <span class="pp-text">{e.situation}</span></p>
		<p><span class="pp-label">{t('pupilPage.analysis')}:</span> <span class="pp-text">{e.analysis}</span></p>
		<p><span class="pp-label">{t('pupilPage.shows')}:</span> <span class="pp-text">{e.shows}</span></p>
	</div>
{/each}
{#if c && (c.title || c.description)}
	<div class="pp-block">
		<h3>{t('pupilPage.caseStudy')}: {c.title}</h3>
		<PupilText text={c.description} />
		{#if head.length}
			<div class="pp-table-wrap">
				<table>
					<thead>
						<tr>{#each head as h, i (i)}<th scope="col">{h}</th>{/each}</tr>
					</thead>
					<tbody>
						{#each rows as r, i (i)}
							<tr>{#each r as cell, j (j)}<td>{cell}</td>{/each}</tr>
						{/each}
					</tbody>
				</table>
			</div>
		{/if}
		{#if c.questions.length}
			<h4>{t('pupilPage.questions')}</h4>
			<ol>
				{#each c.questions as q, i (i)}<li class="pp-text">{q.text}</li>{/each}
			</ol>
		{/if}
	</div>
{/if}
