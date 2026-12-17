<script lang="ts">
	/** Phase 22 (the pilot teacher's "Teoria"): an explanation in paragraphs, separated by an empty line. */
	let { text }: { text: string | undefined | null } = $props();
	const paragraphs = $derived(
		(text ?? '')
			.split(/\n\s*\n/)
			.map((p) => p.trim())
			.filter(Boolean)
	);
</script>

{#each paragraphs as p, i (i)}<p class="para">{p}</p>{/each}

<style>
	.para { margin: 0 0 0.6rem; line-height: 1.55; white-space: pre-line; }
</style>
