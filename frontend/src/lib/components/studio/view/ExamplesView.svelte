<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { itemAnchor } from '#lib/studio-items.ts';
	import type { ExamplesContent } from '#lib/studio-types.ts';
	import ItemTools from '../item/ItemTools.svelte';
	import Paragraphs from './Paragraphs.svelte';

	/** Phase 22 (the pilot teacher's "Przykłady"): the examples, each with its item tools, then the case study
	 * with its data and questions (the answers are folded, as in the key). */
	let { content }: { content: ExamplesContent } = $props();
	const c = $derived(content.case_study);
	const head = $derived(c.table?.[0] ?? []);
	const rows = $derived(c.table?.slice(1) ?? []);
</script>

<h4 class="title">{content.title}</h4>
<ol class="examples">
	{#each content.examples as ex, i (i)}
		<li id={itemAnchor('examples', `/examples/${i}`)}>
			<h5>{ex.title}</h5>
			<p><strong>{t('studio.exSituation')}:</strong> {ex.situation}</p>
			<p><strong>{t('studio.exAnalysis')}:</strong> {ex.analysis}</p>
			<p class="shows"><strong>{t('studio.exShows')}:</strong> {ex.shows}</p>
			<ItemTools path="/examples/{i}" />
		</li>
	{/each}
</ol>
<section class="case">
	<h4>{t('studio.caseStudy')}: {c.title}</h4>
	<Paragraphs text={c.description} />
	{#if head.length}
		<div class="scroll">
			<table>
				<thead><tr>{#each head as h, j (j)}<th>{h}</th>{/each}</tr></thead>
				<tbody>
					{#each rows as r, i (i)}<tr>{#each head as _, j (j)}<td>{r[j] ?? ''}</td>{/each}</tr>{/each}
				</tbody>
			</table>
		</div>
	{/if}
	<h5>{t('studio.caseQuestions')}</h5>
	<ol>
		{#each c.questions as q, i (i)}
			<li>
				<p>{q.text}</p>
				<details>
					<summary class="muted">{t('studio.answer')}</summary>
					<p class="text">{q.answer}</p>
				</details>
			</li>
		{/each}
	</ol>
</section>

<style>
	.title { font-size: 1.05rem; margin: 0 0 0.5rem; }
	h4 { font-size: 0.95rem; margin: 0.75rem 0 0.35rem; }
	h5 { font-size: 0.92rem; margin: 0 0 0.3rem; }
	ol { margin: 0; padding-left: 1.25rem; display: grid; gap: 0.75rem; }
	p { margin: 0 0 0.3rem; white-space: pre-line; }
	.shows { padding: 0.3rem 0.5rem; background: var(--accent-soft); border-radius: 6px; }
	.case { margin-top: 1.25rem; padding-top: 0.5rem; border-top: 1px solid var(--border); }
	.scroll { overflow-x: auto; margin: 0.5rem 0 0.75rem; }
	table { border-collapse: collapse; font-size: 0.9rem; }
	th, td { border: 1px solid var(--border); padding: 0.3rem 0.55rem; text-align: left; }
	th { background: var(--accent-soft); }
	summary { cursor: pointer; font-size: 0.9rem; }
</style>
