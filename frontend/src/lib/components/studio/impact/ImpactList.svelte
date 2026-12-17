<script lang="ts">
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { focusItem } from '#lib/studio-focus.svelte.ts';
	import { labelIn } from '#lib/studio-items.ts';
	import { impactReason } from '#lib/studio-pack.ts';
	import type { Impact, Material } from '#lib/studio-types.ts';

	/**
	 * Places an edit may affect: target item (click to go there) and why - the linked item or the
	 * changed value. With `onfix`/`ondismiss` each place gets "Popraw z AI" / "To jest w porządku".
	 * `navigate` off (in the editor) keeps labels as plain text: leaving the tab would drop the edit.
	 */
	let {
		impacts,
		materials,
		disabled = false,
		navigate = true,
		fixBlocked = false,
		onfix,
		ondismiss
	}: {
		impacts: Impact[];
		materials: Material[];
		disabled?: boolean;
		navigate?: boolean;
		/** Phase 22 (B7): "Popraw z AI" waits for the cost tick (a paid API key). */
		fixBlocked?: boolean;
		onfix?: (i: Impact) => void;
		ondismiss?: (i: Impact) => void;
	} = $props();

	const actions = $derived(!STATIC_DEMO && !!(onfix || ondismiss));
</script>

<ul class="list">
	{#each impacts as i (i.id)}
		<li>
			<span class="what">
				{#if navigate}
					<button type="button" class="link" onclick={() => focusItem(i.target.kind, i.target.path)}>
						{labelIn(materials, i.target.kind, i.target.path)}
					</button>
				{:else}
					<strong>{labelIn(materials, i.target.kind, i.target.path)}</strong>
				{/if}
				<span class="muted">{impactReason(i, materials)}</span>
			</span>
			{#if actions}
				<span class="actions">
					{#if onfix}<button type="button" class="btn" onclick={() => onfix(i)} disabled={disabled || fixBlocked}>{t('studio.impactFix')}</button>{/if}
					{#if ondismiss}
						<button type="button" class="btn secondary" onclick={() => ondismiss(i)} {disabled}>{t('studio.impactDismiss')}</button>
					{/if}
				</span>
			{/if}
		</li>
	{/each}
</ul>

<style>
	.list li { align-items: center; padding: 0.5rem 0; }
	.what { display: grid; gap: 0.1rem; min-width: 0; overflow-wrap: anywhere; }
	.link { background: none; border: 0; padding: 0; color: var(--accent); font: inherit; font-weight: 550; cursor: pointer; text-align: left; text-decoration: underline; }
	.actions { display: flex; flex-wrap: wrap; gap: 0.4rem; }
	.actions .btn { padding: 0.25rem 0.75rem; font-size: 0.85rem; }
</style>
