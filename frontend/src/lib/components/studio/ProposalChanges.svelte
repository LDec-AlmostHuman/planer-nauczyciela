<script lang="ts">
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import { label } from '#lib/studio.ts';
	import { hasChanges, type Changes } from '#lib/studio-changes.ts';

	/** Phase 27: what "Popraw" changed - or plainly that it changed nothing. */
	let { changes, note }: { changes: Changes; note: string } = $props();
	const parts = $derived(changes.parts.map((p) => t(`studio.${p}` as TKey)).join(', '));
	const names = (kinds: string[]) => kinds.map((k) => label('kind', k)).join(', ');
</script>

<section class="card" role="status" aria-labelledby="changes-title">
	{#if hasChanges(changes)}
		<h2 id="changes-title">{t('studio.changesTitle')}</h2>
		{#if note}<p class="muted">{t('studio.changesNote', { note })}</p>{/if}
		<ul>
			{#if changes.added.length}<li>{t('studio.changesAdded', { names: names(changes.added) })}</li>{/if}
			{#if changes.removed.length}<li>{t('studio.changesRemoved', { names: names(changes.removed) })}</li>{/if}
			{#if parts}<li>{t('studio.changesParts', { names: parts })}</li>{/if}
		</ul>
		<p class="muted">{t('studio.changesUndo')}</p>
	{:else}
		<h2 id="changes-title">{t('studio.changesNoneTitle')}</h2>
		<p>{t('studio.changesNone')}</p>
	{/if}
</section>

<style>
	h2 { margin: 0 0 0.4rem; }
	p { margin: 0 0 0.4rem; overflow-wrap: anywhere; }
	ul { margin: 0 0 0.4rem; padding-left: 1.25rem; }
</style>
