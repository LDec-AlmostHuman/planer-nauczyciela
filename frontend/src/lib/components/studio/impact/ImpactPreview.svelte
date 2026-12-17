<script lang="ts">
	import { api } from '#lib/api.ts';
	import { t } from '#lib/i18n/translations.ts';
	import type { Impact, Material, MaterialContent, MaterialKind } from '#lib/studio-types.ts';
	import ImpactList from './ImpactList.svelte';

	/** "Pokaż skutki zmiany" in the material editor: impacts of the unsaved content (nothing saved). */
	let {
		designId,
		kind,
		materials,
		content,
		disabled,
		onfail
	}: {
		designId: string;
		kind: MaterialKind;
		materials: Material[];
		/** The edited content as it would be saved. */
		content: () => MaterialContent;
		disabled: boolean;
		onfail: (e: unknown) => void;
	} = $props();

	let impacts = $state<Impact[] | null>(null);
	let busy = $state(false);

	async function preview() {
		busy = true;
		try {
			impacts = await api<Impact[]>('POST', `/api/studio/designs/${designId}/impact-preview`, { kind, content: content() });
		} catch (e) {
			onfail(e);
		} finally {
			busy = false;
		}
	}
</script>

<div class="preview">
	<button type="button" class="btn secondary" onclick={preview} disabled={disabled || busy}>{t('studio.impactPreview')}</button>
	{#if impacts && !impacts.length}
		<p class="muted">{t('studio.impactPreviewNone')}</p>
	{:else if impacts}
		<p>{t('studio.impactTitle')}</p>
		<ImpactList {impacts} {materials} navigate={false} />
	{/if}
</div>

<style>
	.preview { display: grid; gap: 0.5rem; justify-items: start; margin: 0 0 0.9rem; }
	.preview p { margin: 0; }
	.preview :global(.list) { justify-self: stretch; }
</style>
