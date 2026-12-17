<script lang="ts">
	import { onMount } from 'svelte';
	import LocalLinkNotice from '#lib/components/class/LocalLinkNotice.svelte';
	import { apiHref } from '#lib/demo.ts';
	import { loadFeatures, pupilBase } from '#lib/features.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { opensOnlyHere } from '#lib/pupil-class.ts';
	import { roundUrl } from '#lib/student-round.ts';
	import type { Round } from '#lib/studio-types.ts';

	/** The anonymous link for students with a copy button, and its QR code (Phase 11, CR-04). */
	let { designId, round }: { designId: string; round: Round } = $props();

	onMount(() => {
		loadFeatures();
	});

	const url = $derived(roundUrl(round.path, pupilBase.url));
	/** Phase 27: no QR code for a link no phone can open. */
	const here = $derived(opensOnlyHere(pupilBase.url, location.hostname));
	// The server encodes exactly this link (it checks that it ends with this round's /u/{token}).
	const qr = $derived(apiHref(`/api/studio/designs/${designId}/round/qr.svg?link=${encodeURIComponent(url)}`));
	let copied = $state<'' | 'ok' | 'failed'>('');
	let field: HTMLInputElement | undefined = $state();

	async function copy() {
		try {
			await navigator.clipboard.writeText(url);
			copied = 'ok';
		} catch {
			copied = 'failed';
			field?.select();
		}
		setTimeout(() => (copied = ''), 3000);
	}
</script>

<LocalLinkNotice />
<div class="share">
	<div class="link">
		<div class="field">
			<label for="round-link">{t('round.linkLabel')}</label>
			<input id="round-link" bind:this={field} value={url} readonly onfocus={(e) => e.currentTarget.select()} />
		</div>
		<div class="copy">
			<button type="button" class="btn" onclick={copy}>{t('round.copy')}</button>
			{#if copied === 'ok'}
				<span class="muted" role="status">{t('round.copied')}</span>
			{:else if copied === 'failed'}
				<span class="muted" role="status">{t('round.copyFailed')}</span>
			{/if}
		</div>
		{#if !here}<p class="muted">{t('round.shareHint')}</p>{/if}
	</div>
	{#if !here}
	<figure>
		<img src={qr} alt={t('round.qrAlt')} width="180" height="180" />
		<figcaption><a href={qr} download="kod-qr-lekcja.svg">{t('round.qrDownload')}</a></figcaption>
	</figure>
	{/if}
</div>

<style>
	.share { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 1rem 1.5rem; align-items: start; }
	.link { min-width: 0; }
	.copy { display: flex; gap: 0.5rem 0.75rem; align-items: center; flex-wrap: wrap; margin-bottom: 0.75rem; }
	figure { margin: 0; display: grid; gap: 0.35rem; justify-items: center; }
	img { width: 180px; height: 180px; background: #fff; border: 1px solid var(--border); border-radius: 8px; padding: 0.4rem; }
	figcaption { font-size: 0.9rem; }
	@media (max-width: 600px) {
		.share { grid-template-columns: minmax(0, 1fr); }
	}
</style>
