<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';

	/** Phase 24 B (Phase 20 revision 2, item 16 - "inna (wpisz)"): a select of catalog codes with
	 * "inna (wpisz)" at the end. Choosing it shows a text field, and the teacher's text is stored
	 * in place of the code (the backend takes a code or one line of the teacher's own words).
	 * A stored value that is not on the list opens with the text field. The parent's `<label>`
	 * names the select by `id`. */
	let {
		value = $bindable(),
		codes,
		label,
		id,
		noneLabel,
		ownLabel,
		ownPlaceholder,
		max
	}: {
		value: string | null | undefined;
		codes: readonly string[];
		label: (code: string) => string;
		id: string;
		noneLabel: string;
		ownLabel: string;
		ownPlaceholder: string;
		max: number;
	} = $props();

	const OWN = '__own';
	let picked = $state(false);
	// The list may arrive later (the reference data) - until then a stored value is not "own".
	const own = $derived(picked || (!!value && codes.length > 0 && !codes.includes(value)));

	function choose(e: Event) {
		const v = (e.currentTarget as HTMLSelectElement).value;
		picked = v === OWN;
		value = v === OWN ? '' : v;
	}
</script>

<select {id} value={own ? OWN : (value ?? '')} onchange={choose}>
	<option value="">{noneLabel}</option>
	{#each codes as c (c)}<option value={c}>{label(c)}</option>{/each}
	<option value={OWN}>{t('classes.ownOption')}</option>
</select>
{#if own}
	<label class="own" for="{id}-own">{ownLabel}</label>
	<input id="{id}-own" bind:value maxlength={max} placeholder={ownPlaceholder} />
{/if}

<style>
	.own { margin-top: 0.5rem; }
</style>
