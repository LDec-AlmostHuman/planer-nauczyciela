<script lang="ts">
	import { fmtStamp, t } from '#lib/i18n/translations.ts';
	import { sourceLabel } from '#lib/studio-pack.ts';
	import type { VersionEntry } from '#lib/studio-types.ts';

	/** Saved earlier versions (newest first), loaded when opened; each one can be restored. */
	let {
		title,
		confirmText,
		disabled,
		load,
		onrestore,
		onfail
	}: {
		title: string;
		confirmText: string;
		disabled: boolean;
		load: () => Promise<VersionEntry[]>;
		onrestore: (versionId: string) => Promise<unknown>;
		onfail: (e: unknown) => void;
	} = $props();

	let versions = $state<VersionEntry[]>([]);
	let loading = $state(false);
	let busy = $state(false);

	async function opened(e: Event) {
		if (!(e.currentTarget as HTMLDetailsElement).open) return;
		loading = true;
		try {
			versions = await load();
		} catch (err) {
			onfail(err);
		} finally {
			loading = false;
		}
	}

	async function restore(v: VersionEntry) {
		if (!confirm(confirmText)) return;
		busy = true;
		try {
			await onrestore(v.id);
		} catch (err) {
			onfail(err);
		} finally {
			busy = false;
		}
	}
</script>

<details class="history" ontoggle={opened}>
	<summary>{title}</summary>
	<!-- Phase 20 (the pilot teacher: "nie bardzo rozumiem, skąd się biorą wersje"). -->
	<p class="muted why">{t('studio.historyWhy')}</p>
	{#if loading}
		<p class="muted">{t('common.loading')}</p>
	{:else if !versions.length}
		<p class="muted">{t('studio.historyEmpty')}</p>
	{:else}
		<ul class="list">
			{#each versions as v (v.id)}
				<li>
					<span>{fmtStamp(v.created_at)} <span class="muted">{sourceLabel(v.source)}</span></span>
					<button type="button" class="btn secondary" onclick={() => restore(v)} disabled={disabled || busy}>
						{t('studio.restore')}
					</button>
				</li>
			{/each}
		</ul>
	{/if}
</details>

<style>
	.why { font-size: 0.85rem; margin: 0.3rem 0 0.5rem; }
	summary { cursor: pointer; font-size: 0.9rem; }
	.history p { margin: 0.5rem 0 0; }
	.list li { padding: 0.4rem 0; align-items: center; }
	.list .btn { padding: 0.2rem 0.7rem; font-size: 0.85rem; }
</style>
