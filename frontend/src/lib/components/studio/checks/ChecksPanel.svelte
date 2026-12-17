<script lang="ts">
	import { api } from '#lib/api.ts';
	import { t } from '#lib/i18n/translations.ts';
	import type { ChecksResult, Design } from '#lib/studio-types.ts';
	import CheckList from './CheckList.svelte';
	import ReviewSection from './ReviewSection.svelte';

	/**
	 * "Sprawdź przed udostępnieniem": deterministic checks of the pack (green when consistent,
	 * else errors and warnings with links to the items), plus the optional AI review.
	 * The checks run again whenever the materials or open impacts change and no job is running.
	 */
	let {
		design,
		generating,
		disabled,
		run,
		onfail
	}: {
		design: Design;
		generating: boolean;
		disabled: boolean;
		run: (method: string, path: string, body?: unknown) => Promise<boolean>;
		onfail: (e: unknown) => void;
	} = $props();

	let result = $state<ChecksResult | null>(null);
	let loading = $state(false);

	const designId = $derived(design.id);
	// Changes on every save, undo, restore, regeneration, lock and handled impact.
	const stamp = $derived(
		design.materials.map((m) => `${m.kind}:${m.versions}:${m.locked}:${m.locked_items.length}`).join('|') +
			`#${design.impacts.length}#${design.updated_at}`
	);

	async function check() {
		loading = true;
		try {
			result = await api<ChecksResult>('GET', `/api/studio/designs/${designId}/checks`);
		} catch (e) {
			onfail(e);
		} finally {
			loading = false;
		}
	}

	$effect(() => {
		if (generating || !stamp) return;
		check();
	});

	const errors = $derived(result?.checks.filter((c) => c.level === 'error') ?? []);
	const warnings = $derived(result?.checks.filter((c) => c.level !== 'error') ?? []);
</script>

<section class="card">
	<div class="head">
		<h2>{t('studio.checksTitle')}</h2>
		<button type="button" class="btn secondary" onclick={check} disabled={loading || generating}>{t('studio.checksRun')}</button>
	</div>
	<p class="muted">{t('studio.checksLead')}</p>
	{#if !result}
		<p class="muted">{t('common.loading')}</p>
	{:else if result.ok && !result.checks.length}
		<p class="notice ok">{t('studio.checksOk')}</p>
	{:else}
		{#if result.ok}<p class="notice ok">{t('studio.checksOk')}</p>{/if}
		<CheckList title={t('studio.checksErrors')} checks={errors} materials={design.materials} />
		<CheckList title={t('studio.checksWarnings')} checks={warnings} materials={design.materials} />
	{/if}
	<ReviewSection {design} {disabled} {run} />
</section>

<style>
	.head { display: flex; gap: 0.5rem 1rem; flex-wrap: wrap; align-items: center; justify-content: space-between; }
	.head h2 { margin: 0; }
	.head .btn { padding: 0.3rem 0.8rem; font-size: 0.9rem; }
	p { margin: 0.5rem 0 0; }
</style>
