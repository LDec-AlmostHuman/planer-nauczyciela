<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { MaterialsItem, Unit } from '#lib/types.ts';
	import MaterialsEditor from './MaterialsEditor.svelte';
	import RequirementsView from './RequirementsView.svelte';
	import StudentPartView from './StudentPartView.svelte';
	import SupportPartView from './SupportPartView.svelte';

	/** One unit's materials as a collapsible card; `item` is missing when that unit failed. */
	let {
		programmeId,
		unit,
		item,
		onsaved,
		onfail
	}: {
		programmeId: string;
		unit: Unit;
		item: MaterialsItem | undefined;
		onsaved: (m: MaterialsItem) => void;
		onfail: (e: unknown) => void;
	} = $props();

	let editing = $state(false);

	function saved(m: MaterialsItem) {
		editing = false;
		onsaved(m);
	}
</script>

<details class="card">
	<summary>
		<strong>{t('programme.unit', { i: unit.index })}: {unit.title}</strong>
		{#if item?.ai_generated && !item.edited}
			<span class="badge">{t('programme.aiMarker')}</span>
		{/if}
	</summary>
	{#if !item}
		<p class="muted">{t('materials.unitMissing')}</p>
	{:else if editing}
		<MaterialsEditor {programmeId} {item} onsave={saved} oncancel={() => (editing = false)} {onfail} />
	{:else}
		<div class="toolbar">
			<button type="button" class="btn secondary" onclick={() => (editing = true)}>{t('programme.edit')}</button>
		</div>
		<StudentPartView content={item.content} />
		<RequirementsView requirements={item.content.requirements} />
		<SupportPartView support={item.content.support} />
	{/if}
</details>

<style>
	details { padding: 0.9rem 1rem; }
	/* Default display keeps the disclosure marker that shows the card can be expanded. */
	summary { cursor: pointer; }
	summary .badge { margin-left: 0.5rem; }
	.toolbar { display: flex; justify-content: flex-end; margin-top: 0.5rem; }
	.toolbar .btn { padding: 0.25rem 0.75rem; }
</style>
