<script lang="ts">
	/** Titled bullet list; renders nothing when the list is empty. */
	let { title, items, small = false }: { title: string; items: string[] | undefined | null; small?: boolean } = $props();
</script>

{#if items?.length}
	<div class:small>
		<h4>{title}</h4>
		<ul>
			{#each items as item, i (i)}<li>{item}</li>{/each}
		</ul>
	</div>
{/if}

<style>
	h4 { font-size: 0.95rem; margin: 1rem 0 0.35rem; }
	.small h4 { font-size: 0.85rem; font-weight: 500; color: var(--muted); margin: 0.5rem 0 0.2rem; }
	ul { margin: 0; padding-left: 1.25rem; }
</style>
