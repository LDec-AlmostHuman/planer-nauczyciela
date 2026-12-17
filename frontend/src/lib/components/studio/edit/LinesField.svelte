<script lang="ts">
	/** A list of strings edited as a textarea, one item per line (empty lines dropped on save). */
	let { value = $bindable(), id, label }: { value: string[] | undefined; id: string; label: string } = $props();
</script>

<div class="field">
	<label for={id}>{label}</label>
	<textarea {id} bind:value={() => (value ?? []).join('\n'), (v) => (value = v.split('\n'))}></textarea>
</div>

<style>
	textarea { min-height: 4rem; }
</style>
