<script lang="ts">
	import { apiHref, STATIC_DEMO } from '#lib/demo.ts';
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { exportFiles, label } from '#lib/studio.ts';
	import { setItemContext } from '#lib/studio-item-context.ts';
	import type { Check, Material } from '#lib/studio-types.ts';
	import MaterialActions from './MaterialActions.svelte';
	import MaterialDraft from './MaterialDraft.svelte';
	import MaterialEditor from './MaterialEditor.svelte';
	import MaterialView from './MaterialView.svelte';

	/**
	 * One material of the pack: view, edit, create again, download. Phase 09: lock, undo, version
	 * history, and per-item tools inside the view (given the context below).
	 */
	let {
		designId,
		material,
		materials,
		checks = [],
		disabled,
		run,
		onregenerate,
		onsaved,
		onfail,
		onediting
	}: {
		designId: string;
		material: Material;
		/** All materials of the design, for links between items. */
		materials: Material[];
		/** Phase 21: the checks of this material, shown as soon as it is generated. */
		checks?: Check[];
		disabled: boolean;
		run: (method: string, path: string, body?: unknown) => Promise<boolean>;
		/** `false` when nothing was started (cancelled or refused). */
		onregenerate: () => Promise<boolean>;
		/** `reload` asks the page to fetch the design again (content changed, impacts may follow). */
		onsaved: (m: Material, reload?: boolean) => void;
		onfail: (e: unknown) => void;
		/** Told whether the editor is open (the tabs ask before leaving it). */
		onediting?: (open: boolean) => void;
	} = $props();

	let editing = $state(false);
	$effect(() => onediting?.(editing));
	// Phase 22 (B7): "Utwórz ponownie" with a paid key, after the tick.
	const cost = new CostGate();
	const files = $derived(exportFiles(material.kind));

	setItemContext({
		get designId() {
			return designId;
		},
		get material() {
			return material;
		},
		get materials() {
			return materials;
		},
		get disabled() {
			return disabled;
		},
		run: (method, path, body) => run(method, path, body),
		onsaved: (m) => onsaved(m),
		onfail: (e) => onfail(e)
	});
</script>

<article>
	<header>
		<h3>{label('kind', material.kind)}</h3>
		{#if material.ai_generated && !material.edited}
			<span class="badge">{t('programme.aiMarker')}</span>
		{:else if material.edited}
			<span class="badge">{t('studio.edited')}</span>
		{/if}
		{#if material.locked}<span class="badge">{t('studio.lockedBadge')}</span>{/if}
		{#if !editing}
			<div class="actions">
				<button type="button" class="btn secondary" onclick={() => (editing = true)} {disabled}>{t('studio.edit')}</button>
				{#if !material.locked}
					<CostConfirm gate={cost} {disabled} />
					<button type="button" class="btn secondary" onclick={() => cost.go(onregenerate)} disabled={disabled || !cost.ok}>
						{t('studio.regenerate')}
					</button>
				{/if}
			</div>
		{/if}
	</header>
	{#if !STATIC_DEMO && !editing}
		<!-- Phase 21: draft or approved, "Zatwierdź", "Popraw", file errors and checks. -->
		<MaterialDraft {material} {checks} {materials} {disabled} {run} />
		<p class="downloads">
			<span class="muted">{t('studio.download')}</span>
			{#each files as f (f.file)}
				<a class="btn secondary" href={apiHref(`/api/studio/designs/${designId}/export/${f.file}`)} download>{t(f.label)}</a>
			{/each}
		</p>
		<!-- Phase 20 (the pilot teacher): no print/send hint in the studio; the class's downloads keep it. -->
		<MaterialActions {designId} {material} {disabled} {onsaved} {onfail} />
	{/if}
	{#if editing}
		<MaterialEditor
			{designId}
			{material}
			{materials}
			onsave={(m) => {
				editing = false;
				onsaved(m, true);
			}}
			oncancel={() => (editing = false)}
			{onfail}
		/>
	{:else}
		<MaterialView {material} />
	{/if}
</article>

<style>
	header { display: flex; gap: 0.5rem 0.75rem; align-items: center; flex-wrap: wrap; margin-bottom: 0.5rem; }
	h3 { margin: 0; font-size: 1.05rem; }
	.actions { display: flex; gap: 0.5rem; flex-wrap: wrap; align-items: center; margin-left: auto; }
	.actions .btn, .downloads .btn { padding: 0.3rem 0.8rem; font-size: 0.9rem; }
	.downloads { display: flex; gap: 0.5rem; align-items: center; flex-wrap: wrap; margin: 0 0 0.4rem; }
</style>
