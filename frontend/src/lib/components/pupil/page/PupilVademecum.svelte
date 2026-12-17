<script lang="ts">
	import type { VademecumContent } from '#lib/studio-types.ts';

	/** Phase 22 (D2): an older lesson's vademecum - terms by section. */
	let { content }: { content: VademecumContent } = $props();
</script>

{#if content.title}<h3>{content.title}</h3>{/if}
{#each content.sections as s, i (i)}
	<div class="pp-block">
		<h3>{s.title}</h3>
		<dl class="pp-terms">
			{#each s.items as item, j (j)}
				<div>
					<dt>{item.term}</dt>
					<dd>
						{item.explanation}
						{#if item.example}<span class="pp-example">{item.example}</span>{/if}
					</dd>
				</div>
			{/each}
		</dl>
	</div>
{/each}
