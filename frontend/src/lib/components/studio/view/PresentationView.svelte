<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { itemAnchor } from '#lib/studio-items.ts';
	import type { PresentationContent } from '#lib/studio-types.ts';
	import ItemTools from '../item/ItemTools.svelte';

	/** Slides as 16:9 cards; speaker notes and item tools (Phase 09) below each slide. */
	let { content }: { content: PresentationContent } = $props();
</script>

<div class="slides">
	{#each content.slides as s, i (i)}
		<figure id={itemAnchor('presentation', `/slides/${i}`)}>
			<div class="slide">
				<span class="no muted">{i + 1}</span>
				<h4>{s.title}</h4>
				<ul>
					{#each s.bullets as b, j (j)}<li>{b}</li>{/each}
				</ul>
				{#if s.example}<p class="example">{s.example}</p>{/if}
			</div>
			{#if s.notes}
				<figcaption class="muted">{t('studio.slideNotes')} {s.notes}</figcaption>
			{/if}
			<ItemTools path="/slides/{i}" />
		</figure>
	{/each}
</div>

<style>
	.slides { display: grid; grid-template-columns: repeat(auto-fill, minmax(260px, 1fr)); gap: 1rem; }
	figure { margin: 0; display: grid; gap: 0.35rem; align-content: start; min-width: 0; }
	/* Phase 20 (the pilot teacher: slides covered the text below them): 16:9 is now a minimum that grows with
	   the slide's text - a fixed aspect-ratio box let longer slides spill over the notes and tools
	   below (Safari keeps such a grid item at its ratio). The float sets the minimum height. */
	.slide {
		position: relative; padding: 0.9rem 1rem; border: 1px solid var(--border);
		border-radius: 8px; background: var(--surface); box-shadow: var(--shadow); font-size: 0.85rem; overflow-wrap: anywhere;
	}
	.slide::before { content: ''; float: left; width: 1px; margin-left: -1px; padding-top: 56.25%; }
	.slide::after { content: ''; display: block; clear: both; }
	.no { position: absolute; top: 0.4rem; right: 0.6rem; font-size: 0.75rem; }
	h4 { margin: 0 1rem 0.4rem 0; font-size: 1rem; color: var(--accent); }
	ul { margin: 0; padding-left: 1.1rem; }
	.example { margin: 0.4rem 0 0; padding: 0.3rem 0.5rem; background: var(--accent-soft); border-radius: 6px; }
	figcaption { font-size: 0.85rem; }
</style>
