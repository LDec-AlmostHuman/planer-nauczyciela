<script lang="ts">
	import { itemAnchor } from '#lib/studio-items.ts';
	import type { VademecumContent } from '#lib/studio-types.ts';
	import ItemTools from '../item/ItemTools.svelte';

	/** Short notes for students: sections of terms with explanations and examples.
	 * Each entry ends with its item tools (Phase 09). */
	let { content }: { content: VademecumContent } = $props();
</script>

<h4 class="title">{content.title}</h4>
{#each content.sections as s, i (i)}
	<section>
		<h4>{s.title}</h4>
		<dl>
			{#each s.items as item, j (j)}
				<dt id={itemAnchor('vademecum', `/sections/${i}/items/${j}`)}>{item.term}</dt>
				<dd>
					{item.explanation}
					{#if item.example}<span class="example">{item.example}</span>{/if}
					<ItemTools path="/sections/{i}/items/{j}" />
				</dd>
			{/each}
		</dl>
	</section>
{/each}

<style>
	.title { font-size: 1.05rem; margin: 0 0 0.5rem; }
	section { margin-bottom: 1rem; }
	h4 { font-size: 0.95rem; margin: 0.75rem 0 0.35rem; }
	dl { margin: 0; }
	dt { font-weight: 600; margin-top: 0.5rem; }
	dd { margin: 0.1rem 0 0 1rem; }
	.example { display: block; margin-top: 0.25rem; padding: 0.3rem 0.5rem; background: var(--accent-soft); border-radius: 6px; }
</style>
