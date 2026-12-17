<script lang="ts">
	import { untrack } from 'svelte';
	import { api } from '#lib/api.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { videoDraft, videoFromDraft } from '#lib/studio-media.ts';
	import type { TeacherSource, Video } from '#lib/studio-types.ts';
	import VideoFields from './VideoFields.svelte';

	/**
	 * Phase 12 (CR-03): film details of a saved link source (PUT /api/studio/sources/{id}/video).
	 * "To jest film" off saves `video: null`. Plain buttons: it lives inside the wizard form.
	 */
	let {
		source,
		onsaved,
		oncancel,
		onfail
	}: {
		source: TeacherSource;
		onsaved: (s: TeacherSource) => void;
		oncancel: () => void;
		onfail: (e: unknown) => void;
	} = $props();

	const start = untrack(() => source.video ?? null);
	let isVideo = $state(start !== null);
	let draft = $state(videoDraft(start));
	let busy = $state(false);
	const video = $derived(isVideo ? videoFromDraft(draft) : null);
	const bad = $derived(isVideo && video === null);

	async function save() {
		if (bad) return;
		busy = true;
		try {
			const res = await api<TeacherSource | null>('PUT', `/api/studio/sources/${source.id}/video`, { video });
			// The answer is the updated source; keep the sent details if it carries none.
			onsaved(res && typeof res === 'object' && 'id' in res ? res : { ...source, video: video as Video | null });
		} catch (e) {
			onfail(e);
		} finally {
			busy = false;
		}
	}
</script>

<div class="edit">
	<label class="check"><input type="checkbox" bind:checked={isVideo} /> {t('studio.videoToggle')}</label>
	{#if isVideo}
		<VideoFields bind:draft id="src-video-{source.id}" />
		{#if bad}<p class="notice warn">{t('studio.videoBadTime')}</p>{/if}
	{/if}
	<div class="actions">
		<button type="button" class="btn" onclick={save} disabled={busy || bad}>{t('studio.videoSave')}</button>
		<button type="button" class="btn secondary" onclick={oncancel} disabled={busy}>{t('common.cancel')}</button>
	</div>
</div>

<style>
	.edit { border: 1px solid var(--border); border-radius: var(--radius); padding: 0.75rem 1rem; margin: 0.25rem 0 0.5rem; }
	.check { display: flex; gap: 0.4rem; align-items: center; margin-bottom: 0.75rem; }
	.actions { display: flex; gap: 0.75rem; flex-wrap: wrap; }
</style>
