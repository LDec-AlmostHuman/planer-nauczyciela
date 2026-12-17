<script lang="ts">
	import { tick } from 'svelte';
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { failedKinds, label } from '#lib/studio.ts';
	import { isGenerated, KEY_SOURCES } from '#lib/studio-kinds.ts';
	import { ALL_KINDS } from '#lib/studio-media.ts';
	import { studioFocus } from '#lib/studio-focus.svelte.ts';
	import { itemAnchor } from '#lib/studio-items.ts';
	import type { Design, Material, MaterialKind } from '#lib/studio-types.ts';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import AddMaterial from './AddMaterial.svelte';
	import AnswerKeyCard from './AnswerKeyCard.svelte';
	import MaterialCard from './MaterialCard.svelte';

	/**
	 * Step 4 "Gotowa lekcja": one tab per material in the pack scope. Phase 09: answers "go to this
	 * item" requests (checks, impacts, links) by opening the tab and scrolling to the item.
	 */
	let {
		design,
		generating,
		busy,
		run,
		onsaved,
		onfail
	}: {
		design: Design;
		generating: boolean;
		busy: boolean;
		run: (method: string, path: string, body?: unknown) => Promise<boolean>;
		/** `reload` asks the page to fetch the design again (content changed, impacts may follow). */
		onsaved: (m: Material, reload?: boolean) => void;
		onfail: (e: unknown) => void;
	} = $props();

	const scope = $derived.by(() => {
		const wanted = design.proposal?.pack_scope.length ? design.proposal.pack_scope : design.settings.pack_scope;
		return ALL_KINDS.filter((k) => wanted.includes(k) || design.materials.some((m) => m.kind === k));
	});
	let chosen = $state<MaterialKind | null>(null);
	const active = $derived(chosen && scope.includes(chosen) ? chosen : (scope[0] ?? null));
	const material = $derived(design.materials.find((m) => m.kind === active) ?? null);
	const failed = $derived(failedKinds(design.jobs));
	/** Phase 22: materials waiting for the answer from the teacher's own chat (the panel above). */
	const inChat = $derived(design.jobs.filter((j) => j.stage === 'material' && j.status === 'paste').map((j) => j.kind));
	/** Phase 21: a built material (the answer key) is ready when its sources in the pack are. */
	const has = (k: MaterialKind) => design.materials.some((m) => m.kind === k);
	/** Phase 27 (the pilot teacher's test 4): what is not there and nobody is making - one button for all. */
	const missing = $derived(generating || inChat.length ? [] : scope.filter((k) => isGenerated(k) && !has(k)));
	const builtReady = $derived(
		KEY_SOURCES.some((k) => scope.includes(k) && has(k)) &&
			KEY_SOURCES.every((k) => !scope.includes(k) || design.materials.some((m) => m.kind === k && m.approved))
	);
	let editing = $state(false);

	$effect(() => {
		const target = studioFocus.target;
		if (!target) return;
		studioFocus.target = null;
		if (target.kind !== active) {
			if (editing && !confirm(t('studio.confirmLeaveEdit'))) return;
			editing = false;
		}
		chosen = target.kind;
		tick().then(() => {
			const el = document.getElementById(target.path ? itemAnchor(target.kind, target.path) : 'studio-materials');
			el?.scrollIntoView({ behavior: 'smooth', block: 'center' });
		});
	});

	/** `false` when the teacher cancels (the cost tick then stays for the next try). */
	async function regenerate(kind: MaterialKind): Promise<boolean> {
		if (!confirm(t('studio.confirmRegenerate'))) return false;
		return run('POST', `/materials/${kind}/regenerate`);
	}
	// Phase 22 (B7): "Utwórz ponownie" of a missing material, with a paid key after the tick.
	const cost = new CostGate();
</script>

<section class="card" id="studio-materials">
	<h2>{t('studio.materialsTitle')}</h2>
	<div class="tabs" role="tablist">
		{#each scope as k (k)}
			<button
				type="button"
				role="tab"
				aria-selected={k === active}
				class={k === active ? 'btn' : 'btn secondary'}
				onclick={() => (chosen = k)}
			>
				{label('kind', k)}
				{#if isGenerated(k) && !has(k)}<span class="dot" aria-hidden="true">…</span>{/if}
				<!-- Phase 21: approved materials are ticked; the answer key when its sources are. -->
				{#if isGenerated(k) ? design.materials.some((m) => m.kind === k && m.approved) : builtReady}
					<span class="dot" title={t('studio.approvedBadge')} aria-label={t('studio.approvedBadge')}>✓</span>
				{/if}
			</button>
		{/each}
	</div>
	{#if !STATIC_DEMO}
		<AddMaterial {scope} {missing} disabled={busy || generating} {run} onadded={(k) => (chosen = k)} />
	{/if}
	{#if active}
		<div role="tabpanel">
			{#if !isGenerated(active)}
				<AnswerKeyCard {design} {scope} />
			{:else if material}
				{#key material}
					<MaterialCard
						designId={design.id}
						{material}
						materials={design.materials}
						checks={design.checks.filter((c) => c.kind === material.kind)}
						disabled={busy || generating}
						{run}
						onediting={(open) => (editing = open)}
						onregenerate={() => regenerate(material.kind)}
						{onsaved}
						{onfail}
					/>
				{/key}
			{:else if active && inChat.includes(active)}
				<p class="notice">{t('studio.materialInChat')}</p>
			{:else if generating && !failed.includes(active)}
				<p class="muted">{t('studio.materialPending')}</p>
			{:else}
				<p class="notice warn">{t('studio.materialMissing')}</p>
				<div class="again">
					<CostConfirm gate={cost} disabled={busy || generating} />
					<button
						type="button"
						class="btn secondary"
						onclick={() => active && cost.go(() => regenerate(active))}
						disabled={busy || generating || !cost.ok}
					>
						{t('studio.regenerate')}
					</button>
				</div>
			{/if}
		</div>
	{/if}
</section>

<style>
	.again { display: flex; flex-wrap: wrap; gap: 0.5rem 0.75rem; align-items: center; }
	.tabs { display: flex; flex-wrap: wrap; gap: 0.4rem; margin-bottom: 1rem; }
	.tabs .btn { padding: 0.35rem 0.85rem; }
	.dot { margin-left: 0.25rem; }
</style>
