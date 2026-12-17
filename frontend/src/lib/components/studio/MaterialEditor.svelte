<script lang="ts">
	import { untrack } from 'svelte';
	import { api } from '#lib/api.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { cleanContent } from '#lib/studio.ts';
	import { withPackDefaults } from '#lib/studio-pack.ts';
	import type {
		AdaptedContent,
		AnimationContent,
		ExamplesContent,
		ExitTicketContent,
		Impact,
		Material,
		MaterialContent,
		NoteContent,
		PresentationContent,
		QuizContent,
		ScenarioContent,
		SpreadsheetContent,
		TestContent,
		VademecumContent,
		WorksheetContent
	} from '#lib/studio-types.ts';
	import AdaptedEditor from './edit/AdaptedEditor.svelte';
	import AnimationEditor from './edit/AnimationEditor.svelte';
	import ExamplesEditor from './edit/ExamplesEditor.svelte';
	import ExitTicketEditor from './edit/ExitTicketEditor.svelte';
	import NoteEditor from './edit/NoteEditor.svelte';
	import PresentationEditor from './edit/PresentationEditor.svelte';
	import QuizEditor from './edit/QuizEditor.svelte';
	import ScenarioEditor from './edit/ScenarioEditor.svelte';
	import SpreadsheetEditor from './edit/SpreadsheetEditor.svelte';
	import VademecumEditor from './edit/VademecumEditor.svelte';
	import WorksheetEditor from './edit/WorksheetEditor.svelte';
	import ImpactPreview from './impact/ImpactPreview.svelte';

	/**
	 * Field-by-field editor of one material; a saved material is kept when the pack is recreated.
	 * Phase 09: "Pokaż skutki zmiany" before saving; the save answers with the material and its
	 * impacts (also stored on the design, where the page shows them).
	 */
	let {
		designId,
		material,
		materials,
		onsave,
		oncancel,
		onfail
	}: {
		designId: string;
		material: Material;
		/** All materials of the design, for impact labels. */
		materials: Material[];
		onsave: (m: Material) => void;
		oncancel: () => void;
		onfail: (e: unknown) => void;
	} = $props();

	// Private deep copy of the content while editing.
	const kind = untrack(() => material.kind);
	let content = $state<MaterialContent>(structuredClone(untrack(() => $state.snapshot(material.content)) as MaterialContent));
	let busy = $state(false);

	async function save(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		try {
			const body = { content: cleanContent($state.snapshot(content)) };
			const res = await api<{ material: Material; impacts: Impact[] }>('PUT', `/api/studio/designs/${designId}/materials/${kind}`, body);
			onsave(withPackDefaults(res.material));
		} catch (err) {
			onfail(err);
		} finally {
			busy = false;
		}
	}
</script>

<form class="editor" onsubmit={save}>
	<p class="muted">{t('studio.editHint')}</p>
	{#if kind === 'scenario'}
		<ScenarioEditor bind:content={() => content as ScenarioContent, (v) => (content = v)} />
	{:else if kind === 'presentation'}
		<PresentationEditor bind:content={() => content as PresentationContent, (v) => (content = v)} />
	{:else if kind === 'worksheet'}
		<WorksheetEditor bind:content={() => content as WorksheetContent, (v) => (content = v)} />
	{:else if kind === 'vademecum'}
		<VademecumEditor bind:content={() => content as VademecumContent, (v) => (content = v)} />
	{:else if kind === 'animation'}
		<AnimationEditor bind:content={() => content as AnimationContent, (v) => (content = v)} />
	{:else if kind === 'note'}
		<NoteEditor bind:content={() => content as NoteContent, (v) => (content = v)} />
	{:else if kind === 'test'}
		<QuizEditor bind:content={() => content as TestContent, (v) => (content = v)} kind="test" />
	{:else if kind === 'exit_ticket'}
		<ExitTicketEditor bind:content={() => content as ExitTicketContent, (v) => (content = v)} />
	{:else if kind === 'spreadsheet'}
		<SpreadsheetEditor bind:content={() => content as SpreadsheetContent, (v) => (content = v)} />
	{:else if kind === 'quiz'}
		<QuizEditor bind:content={() => content as QuizContent, (v) => (content = v)} />
	{:else if kind === 'examples'}
		<ExamplesEditor bind:content={() => content as ExamplesContent, (v) => (content = v)} />
	{:else if kind === 'adapted'}
		<AdaptedEditor bind:content={() => content as AdaptedContent, (v) => (content = v)} />
	{/if}
	<ImpactPreview {designId} {kind} {materials} content={() => cleanContent($state.snapshot(content))} disabled={busy} {onfail} />
	<div class="actions">
		<button type="submit" class="btn" disabled={busy}>{t('studio.saveMaterial')}</button>
		<button type="button" class="btn secondary" onclick={oncancel} disabled={busy}>{t('common.cancel')}</button>
	</div>
</form>

<style>
	.editor :global(fieldset) { border: 1px solid var(--border); border-radius: var(--radius); padding: 0.75rem 1rem; margin: 0 0 0.9rem; min-width: 0; }
	.editor :global(legend) { font-weight: 600; padding: 0 0.3rem; }
	.actions { display: flex; gap: 0.75rem; flex-wrap: wrap; }
</style>
