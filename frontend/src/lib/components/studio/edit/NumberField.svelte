<script lang="ts">
	/** One whole-number field of a material (minutes, points, answer lines). */
	let { value = $bindable(), id, label, max = 300 }: { value: number; id: string; label: string; max?: number } = $props();
</script>

<div class="field">
	<label for={id}>{label}</label>
	<input {id} type="number" min="0" {max} bind:value />
</div>
