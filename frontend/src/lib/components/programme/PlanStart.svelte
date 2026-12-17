<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { Programme, ScopeRequest } from '#lib/types.ts';
	import { atLeast } from '#lib/studio-level.ts';
	import { uiLevel } from '#lib/ui-level.ts';
	import PromptEditor from './PromptEditor.svelte';
	import ScopeEditor from './ScopeEditor.svelte';

	/**
	 * Phase 21 (plan I): how a new plan starts. "Utwórz nowy rozkład" (semester, hours, scope,
	 * assumptions) at every level; the advanced level may still write the whole instruction for
	 * the assistant itself, as before.
	 */
	let {
		classId,
		busy,
		slots,
		programme = null,
		oncreate,
		oncreatescope,
		onfail
	}: {
		classId: string;
		busy: boolean;
		/** Calendar lessons (reserve limit of the free instruction). */
		slots: number;
		/** A draft plan shown again. */
		programme?: Programme | null;
		oncreate: (prompt: string, reserve: number, hours?: number) => Promise<boolean>;
		oncreatescope: (body: ScopeRequest) => Promise<boolean>;
		onfail: (e: unknown) => void;
	} = $props();

	const advanced = $derived(atLeast(uiLevel(), 'advanced'));
	// A draft made from a free instruction opens on it (advanced level only).
	let own = $state(false);
	$effect(() => {
		if (advanced && programme && !programme.brief?.scope && programme.prompt) own = true;
	});
</script>

{#if own && advanced}
	<PromptEditor
		{busy}
		initial={programme?.prompt ?? ''}
		initialReserve={programme?.reserve ?? 0}
		slots={programme?.total_slots ?? slots}
		undated={programme ? programme.dated === false : slots === 0}
		initialHours={programme?.hours ?? null}
		{oncreate}
	/>
	<button type="button" class="link" onclick={() => (own = false)}>{t('programme.backToScope')}</button>
{:else}
	<ScopeEditor {classId} {busy} initial={programme} oncreate={oncreatescope} {onfail} />
	{#if advanced}
		<button type="button" class="link" onclick={() => (own = true)}>{t('programme.ownPrompt')}</button>
	{/if}
{/if}

<style>
	.link { margin-top: 0.75rem; background: none; border: none; padding: 0; color: var(--accent); cursor: pointer; text-decoration: underline; font: inherit; }
</style>
