<script lang="ts">
	import { apiHref } from '#lib/demo.ts';
	import { fmtStamp, t } from '#lib/i18n/translations.ts';
	import { label, MATERIAL_KINDS } from '#lib/studio.ts';
	import { isGenerated } from '#lib/studio-kinds.ts';
	import type { Design } from '#lib/studio-types.ts';
	import PupilDownloads from './PupilDownloads.svelte';
	import ShareWithPupils from './ShareWithPupils.svelte';

	/**
	 * Phase 21 (the user: "until 'generate the final documents'"): when every chosen material is
	 * approved and its files build, "Generuj dokumenty końcowe" prepares the whole pack at once;
	 * it is then downloaded as one ZIP. A later change makes that material a draft again and the
	 * package waits until it is approved again.
	 */
	let {
		design,
		generating,
		busy,
		run
	}: {
		design: Design;
		generating: boolean;
		busy: boolean;
		run: (method: string, path: string, body?: unknown) => Promise<boolean>;
	} = $props();

	// Phase 21: the answer key is built from the others and goes in with them - nothing to approve.
	const scope = $derived(
		(design.proposal?.pack_scope.length ? design.proposal.pack_scope : MATERIAL_KINDS).filter(isGenerated)
	);
	const material = (k: string) => design.materials.find((m) => m.kind === k);
	const approved = $derived(scope.filter((k) => material(k)?.approved));
	const missing = $derived(scope.filter((k) => !material(k)?.approved).map((k) => label('kind', k)));
	const broken = $derived(scope.filter((k) => material(k)?.doc_error).map((k) => label('kind', k)));
	const ready = $derived(approved.length === scope.length && !broken.length);
	const current = $derived(!!design.final_at && ready);
</script>

<section class="card final" id="studio-final">
	<h2>{t('studio.finalTitle')}</h2>
	<p class="muted">{t('studio.finalLead')}</p>
	<p>{t('studio.finalProgress', { n: approved.length, all: scope.length })}</p>
	{#if missing.length}<p class="muted">{t('studio.finalMissing', { list: missing.join(', ') })}</p>{/if}
	{#if broken.length}<p class="notice error">{t('studio.finalBroken', { list: broken.join(', ') })}</p>{/if}
	{#if current && design.final_at}
		<p class="notice ok">{t('studio.finalReady', { date: fmtStamp(design.final_at) })}</p>
		<div class="actions">
			<a class="btn" href={apiHref(`/api/studio/designs/${design.id}/package.zip`)} download>{t('studio.finalDownload')}</a>
		</div>
		<!-- Phase 22 (D1): what the pupils get, as one offline page. -->
		<PupilDownloads {design} />
	{:else}
		{#if design.final_at}<p class="notice warn">{t('studio.finalOutdated')}</p>{/if}
		<div class="actions">
			<button type="button" class="btn" onclick={() => run('POST', '/final')} disabled={!ready || busy || generating}>
				{t('studio.finalGenerate')}
			</button>
		</div>
	{/if}
	<!-- Phase 23 Stage 1: "Udostępnij uczniom" - also after a later change, to update or withdraw. -->
	<ShareWithPupils {design} />
</section>

<style>
	.final { display: grid; gap: 0.5rem; }
	.final h2, .final p { margin: 0; }
	.actions { display: flex; gap: 0.75rem; flex-wrap: wrap; }
</style>
