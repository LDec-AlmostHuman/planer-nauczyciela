<script lang="ts">
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { getItemContext } from '#lib/studio-item-context.ts';
	import { materialCall } from '#lib/studio-pack.ts';
	import ItemLinks from './ItemLinks.svelte';

	/**
	 * Tools of one item inside a material view: lock marker, links to other materials, lock toggle
	 * and "Utwórz ponownie ten element" with an optional note. Hidden actions in the static demo
	 * and when the whole material is locked.
	 */
	let { path }: { path: string } = $props();

	const ctx = getItemContext();
	const material = $derived(ctx?.material);
	const locked = $derived(!!material && (material.locked || material.locked_items.includes(path)));
	const actions = $derived(!STATIC_DEMO && !!material && !material.locked);
	let asking = $state(false);
	/** Phase 27 (the pilot teacher's test 3: "podział slajdów"): the same form makes two slides of this one. */
	let splitting = $state(false);
	let note = $state('');
	let busy = $state(false);

	async function toggleLock() {
		if (!ctx || !material) return;
		busy = true;
		try {
			const body = { path, locked: !material.locked_items.includes(path) };
			ctx.onsaved(await materialCall(ctx.designId, material.kind, 'PUT', 'item-lock', body));
		} catch (e) {
			ctx.onfail(e);
		} finally {
			busy = false;
		}
	}

	// Phase 22 (B7): a new version of the item - with a paid key, after the tick.
	const cost = new CostGate();

	function ask(split: boolean) {
		splitting = split;
		asking = true;
	}

	async function regenerate(e: SubmitEvent) {
		e.preventDefault();
		if (!ctx || !material || !cost.ok) return;
		const body = { path, ...(note.trim() ? { note: note.trim() } : {}), ...(splitting ? { split: true } : {}) };
		const kind = material.kind;
		if (await cost.go(() => ctx.run('POST', `/materials/${kind}/item-regenerate`, body))) asking = false;
	}
</script>

{#if ctx && material}
	<div class="tools">
		{#if locked}<span class="badge">{t('studio.itemLocked')}</span>{/if}
		<ItemLinks {material} materials={ctx.materials} {path} />
		{#if actions && !asking}
			<span class="actions">
				<button
					type="button"
					class="btn secondary"
					title={material.locked_items.includes(path) ? t('studio.unlockItemTitle') : t('studio.lockItemTitle')}
					onclick={toggleLock}
					disabled={ctx.disabled || busy}
				>
					{material.locked_items.includes(path) ? t('studio.unlockItem') : t('studio.lockItem')}
				</button>
				{#if !locked}
					<button type="button" class="btn secondary" title={t('studio.regenerateItemTitle')} onclick={() => ask(false)} disabled={ctx.disabled || busy}>
						{t('studio.regenerateItem')}
					</button>
					{#if material.kind === 'presentation'}
						<button type="button" class="btn secondary" title={t('studio.splitItemTitle')} onclick={() => ask(true)} disabled={ctx.disabled || busy}>
							{t('studio.splitItem')}
						</button>
					{/if}
				{/if}
			</span>
		{/if}
	</div>
	{#if actions && asking}
		<form class="ask" onsubmit={regenerate}>
			<div class="field">
				<label for="regen-{material.kind}{path}">{t(splitting ? 'studio.splitNote' : 'studio.regenerateNote')}</label>
				<input id="regen-{material.kind}{path}" bind:value={note} maxlength="1000" placeholder={t(splitting ? 'studio.splitNotePlaceholder' : 'studio.regenerateNotePlaceholder')} />
			</div>
			{#if cost.who}<span class="tick"><CostConfirm gate={cost} disabled={ctx.disabled} /></span>{/if}
			<button type="submit" class="btn" disabled={ctx.disabled || !cost.ok}>{t(splitting ? 'studio.splitSend' : 'studio.regenerateSend')}</button>
			<button type="button" class="btn secondary" onclick={() => (asking = false)}>{t('common.cancel')}</button>
		</form>
	{/if}
{/if}

<style>
	.tools { display: flex; flex-wrap: wrap; gap: 0.35rem 0.75rem; align-items: center; margin: 0.35rem 0 0; }
	.actions { display: flex; flex-wrap: wrap; gap: 0.4rem; margin-left: auto; }
	.actions .btn, .ask .btn { padding: 0.2rem 0.65rem; font-size: 0.8rem; }
	.ask { display: flex; flex-wrap: wrap; gap: 0 0.5rem; align-items: flex-end; margin-top: 0.4rem; }
	.ask .field { flex: 1 1 220px; margin-bottom: 0.5rem; }
	.ask .btn, .ask .tick { margin-bottom: 0.5rem; }
</style>
