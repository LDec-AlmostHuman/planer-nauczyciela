<script lang="ts">
	/** Phase 22 (D2): paragraphs separated by an empty line (the note's "Teoria"), for the pupils. */
	let { text }: { text: string | undefined | null } = $props();
	const paragraphs = $derived(
		(text ?? '')
			.split(/\n\s*\n/)
			.map((p) => p.trim())
			.filter(Boolean)
	);
</script>

{#each paragraphs as p, i (i)}<p class="pp-text">{p}</p>{/each}
