<script lang="ts">
	import { untrack } from 'svelte';
	import { api } from '#lib/api.ts';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { planStore } from '#lib/plan.svelte.ts';
	import type { RequirementMap, ReqStage } from '#lib/types.ts';
	import ReqMapItem from './ReqMapItem.svelte';

	/**
	 * Phase 10 "Mapa wymagań": requirement x stage (introduce / practice / check) with lesson links,
	 * done marks and gaps. Loaded when opened, and again after every lesson change while open.
	 */
	let { programmeId, onfail }: { programmeId: string; onfail: (e: unknown) => void } = $props();

	let open = $state(false);
	let map = $state<RequirementMap | null>(null);

	const missing = $derived(new Map((map?.gaps ?? []).map((g) => [g.key, g.missing] as [string, ReqStage[]])));
	const gapCount = $derived(map ? map.items.filter((i) => missing.get(i.key)?.length).length : 0);

	async function load(id: string) {
		try {
			map = await api<RequirementMap>('GET', `/api/programmes/${id}/requirements`);
		} catch (e) {
			// Demo data recorded before Phase 10 has no map file - show the empty state instead.
			if (STATIC_DEMO) map = { items: [], gaps: [] };
			else onfail(e);
		}
	}

	// Reload on open and whenever lessons change (`revision`), only while the map is open.
	$effect(() => {
		void planStore.revision;
		if (!open) return;
		const id = programmeId;
		untrack(() => load(id));
	});
</script>

<details class="card" bind:open>
	<summary><strong>{t('plan.mapTitle')}</strong></summary>
	<p class="muted">{t('plan.mapLead')}</p>
	{#if !map}
		<p class="muted">{t('common.loading')}</p>
	{:else if map.items.length === 0}
		<p class="muted">{t('plan.mapEmpty')}</p>
	{:else}
		<p>{t('plan.mapCount', { n: map.items.length, gaps: gapCount })}</p>
		<ul class="items">
			{#each map.items as item (item.key)}
				<ReqMapItem {item} missing={missing.get(item.key) ?? []} />
			{/each}
		</ul>
	{/if}
</details>

<style>
	details { padding: 0.9rem 1rem; }
	summary { cursor: pointer; }
	details > p:first-of-type { margin-top: 0.5rem; }
	.items { list-style: none; margin: 0; padding: 0; }
</style>
