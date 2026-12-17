<script lang="ts">
	import { untrack } from 'svelte';
	import MaterialView from '#lib/components/studio/MaterialView.svelte';
	import { errorText } from '#lib/errors.ts';
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import type { Material } from '#lib/studio-types.ts';
	import type { VersionPage } from '#lib/versions.ts';
	import { getVersion } from '#lib/versions-api.ts';

	/**
	 * Phase 23 Stage 3, step A3: one pupil's version to look at before approving - with its answers,
	 * a tab per material, and the class's material at one click to compare.
	 */
	let { base, number, id }: { base: string; number: number; id: string } = $props();

	let page = $state<VersionPage | null>(null);
	let error = $state('');
	let kind = $state('');
	let which = $state<'pupil' | 'class'>('pupil');

	// A new version of the same pupil has a new id. As one value, so the list reading itself again
	// with the same version does not load the preview again.
	const what = $derived(`${base}/${number}/${id}`);

	$effect(() => {
		void what;
		untrack(load);
	});

	async function load() {
		page = null;
		error = '';
		try {
			const p = await getVersion(base, number);
			page = p;
			if (!p.materials.some((m) => m.kind === kind)) kind = p.materials[0]?.kind ?? '';
		} catch (e) {
			error = errorText(e);
		}
	}

	const shown = $derived(
		(which === 'pupil' ? page?.materials : page?.class)?.find((m) => m.kind === kind) as Material | undefined
	);
</script>

<div class="preview">
	{#if error}
		<p class="notice error" role="alert">{error}</p>
	{:else if !page}
		<p class="muted">{t('common.loading')}</p>
	{:else}
		<div class="bar">
			<div class="pick" role="group" aria-label={t('versions.title')}>
				{#each page.materials as m (m.kind)}
					<button type="button" aria-pressed={m.kind === kind} onclick={() => (kind = m.kind)}>{t(`versions.kind_${m.kind}` as TKey)}</button>
				{/each}
			</div>
			<div class="pick" role="group" aria-label={t('versions.previewWhich')}>
				<button type="button" aria-pressed={which === 'pupil'} onclick={() => (which = 'pupil')}>{t('versions.previewPupil')}</button>
				<button type="button" aria-pressed={which === 'class'} onclick={() => (which = 'class')}>{t('versions.previewClass')}</button>
			</div>
		</div>
		{#if shown}<MaterialView material={shown} />{/if}
	{/if}
</div>

<style>
	.preview { display: grid; gap: 0.75rem; padding: 0.9rem; border: 1px solid var(--border); border-radius: var(--radius); min-width: 0; }
	.preview p { margin: 0; }
	.bar { display: flex; gap: 0.6rem; flex-wrap: wrap; justify-content: space-between; }
	.pick { display: flex; gap: 0.35rem; flex-wrap: wrap; }
	.pick button { padding: 0.3rem 0.7rem; font: inherit; font-size: 0.9rem; color: var(--text); background: var(--surface); border: 1px solid var(--border); border-radius: 999px; cursor: pointer; }
	.pick button:first-letter { text-transform: uppercase; }
	.pick button[aria-pressed='true'] { background: var(--accent); border-color: var(--accent); color: var(--accent-text); font-weight: 600; }
</style>
