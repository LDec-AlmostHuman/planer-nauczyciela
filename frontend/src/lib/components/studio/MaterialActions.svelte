<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { materialCall, materialVersions } from '#lib/studio-pack.ts';
	import type { Material } from '#lib/studio-types.ts';
	import VersionHistory from './VersionHistory.svelte';

	/**
	 * Phase 09 actions of a whole material: lock (never overwritten when the pack is created
	 * again), undo the last change, and the version history with restore.
	 */
	let {
		designId,
		material,
		disabled,
		onsaved,
		onfail
	}: {
		designId: string;
		material: Material;
		disabled: boolean;
		/** `reload` asks the page to fetch the design again (content changed, impacts may follow). */
		onsaved: (m: Material, reload?: boolean) => void;
		onfail: (e: unknown) => void;
	} = $props();

	let busy = $state(false);

	async function act(method: string, sub: string, body?: unknown, reload = false) {
		busy = true;
		try {
			onsaved(await materialCall(designId, material.kind, method, sub, body), reload);
		} catch (e) {
			onfail(e);
		} finally {
			busy = false;
		}
	}

	function undo() {
		if (confirm(t('studio.confirmUndo'))) act('POST', 'undo', undefined, true);
	}
</script>

<div class="pack-actions">
	<div class="row">
		<button type="button" class="btn secondary" onclick={() => act('PUT', 'lock', { locked: !material.locked })} disabled={disabled || busy}>
			{material.locked ? t('studio.unlock') : t('studio.lock')}
		</button>
		<button type="button" class="btn secondary" onclick={undo} disabled={disabled || busy || material.versions === 0}>
			{t('studio.undo')}
		</button>
		{#if !material.locked}<span class="muted">{t('studio.lockHint')}</span>{/if}
	</div>
	{#if material.locked}<p class="notice ok">{t('studio.lockedNotice')}</p>{/if}
	<VersionHistory
		title={t('studio.history')}
		confirmText={t('studio.confirmRestore')}
		disabled={disabled || busy}
		load={() => materialVersions(designId, material.kind)}
		onrestore={async (vid) => onsaved(await materialCall(designId, material.kind, 'POST', `versions/${vid}/restore`), true)}
		{onfail}
	/>
</div>

<style>
	.pack-actions { display: grid; gap: 0.5rem; margin: 0 0 1rem; }
	.row { display: flex; flex-wrap: wrap; gap: 0.5rem 0.75rem; align-items: center; }
	.row .btn { padding: 0.3rem 0.8rem; font-size: 0.9rem; }
	.row .muted { font-size: 0.85rem; }
	.notice { margin: 0; }
</style>
