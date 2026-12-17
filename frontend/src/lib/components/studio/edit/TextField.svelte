<script lang="ts">
	/** One text field of a material: single line, or a textarea when `area` is set; `tall` (Phase
	 * 22: the study note's paragraphs) gives the textarea room for a longer text. */
	let {
		value = $bindable(),
		id,
		label,
		area = false,
		tall = false
	}: { value: string | null | undefined; id: string; label: string; area?: boolean; tall?: boolean } = $props();
</script>

<div class="field">
	<label for={id}>{label}</label>
	{#if area}
		<textarea {id} class:tall bind:value={() => value ?? '', (v) => (value = v)}></textarea>
	{:else}
		<input {id} bind:value={() => value ?? '', (v) => (value = v)} />
	{/if}
</div>

<style>
	textarea { min-height: 4rem; }
	textarea.tall { min-height: 12rem; }
</style>
