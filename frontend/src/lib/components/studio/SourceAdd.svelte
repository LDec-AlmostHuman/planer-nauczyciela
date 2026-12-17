<script lang="ts">
	import { api, apiUpload } from '#lib/api.ts';
	import { features } from '#lib/features.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { label } from '#lib/studio.ts';
	import { videoDraft, videoFromDraft } from '#lib/studio-media.ts';
	import type { TeacherSource } from '#lib/studio-types.ts';
	import VideoFields from './VideoFields.svelte';

	/** New source: pasted text, an uploaded file (.txt/.docx/.pdf) or a link kept as a reference. */
	let {
		onadded,
		oncancel,
		onfail
	}: { onadded: (s: TeacherSource) => void; oncancel: () => void; onfail: (e: unknown) => void } = $props();

	const KINDS = ['text', 'file', 'link'] as const;
	let kind = $state<(typeof KINDS)[number]>('text');
	let title = $state('');
	let text = $state('');
	let url = $state('');
	let files = $state<FileList | null>(null);
	let busy = $state(false);
	// Phase 12 (CR-03): a link may be a film with its details (multimedia feature only).
	let isVideo = $state(false);
	let video = $state(videoDraft());
	const withVideo = $derived(kind === 'link' && isVideo && features.multimedia);
	const videoBad = $derived(withVideo && videoFromDraft(video) === null);

	const ready = $derived(
		!!title.trim() && !videoBad && (kind === 'text' ? !!text.trim() : kind === 'link' ? !!url.trim() : !!files?.length)
	);

	/** Enter in a one-line field saves the source instead of submitting the whole wizard. */
	function enter(e: KeyboardEvent) {
		if (e.key !== 'Enter') return;
		e.preventDefault();
		save();
	}

	// A nested <form> is not allowed inside the wizard form, so saving is a plain button.
	async function save() {
		if (!ready) return;
		busy = true;
		try {
			let source: TeacherSource;
			if (kind === 'file' && files?.[0]) {
				const form = new FormData();
				form.append('title', title.trim());
				form.append('file', files[0]);
				source = await apiUpload<TeacherSource>('/api/studio/sources', form);
			} else {
				const link = { kind, title: title.trim(), url: url.trim(), ...(withVideo ? { video: videoFromDraft(video) } : {}) };
				const body = kind === 'text' ? { kind, title: title.trim(), content: text } : link;
				source = await api<TeacherSource>('POST', '/api/studio/sources', body);
			}
			onadded(source);
		} catch (e) {
			onfail(e);
		} finally {
			busy = false;
		}
	}
</script>

<div class="add">
	<div class="kinds" role="radiogroup" aria-label={t('studio.addSource')}>
		{#each KINDS as k (k)}
			<label class="check">
				<input type="radio" name="w-src-kind" value={k} bind:group={kind} />
				{label('srcAdd', k)}
			</label>
		{/each}
	</div>
	<div class="field">
		<label for="w-src-title">{t('studio.sourceTitle')}</label>
		<input id="w-src-title" bind:value={title} maxlength="200" onkeydown={enter} />
	</div>
	{#if kind === 'text'}
		<div class="field">
			<label for="w-src-text">{t('studio.sourceText')}</label>
			<textarea id="w-src-text" bind:value={text}></textarea>
		</div>
	{:else if kind === 'file'}
		<div class="field">
			<label for="w-src-file">{t('studio.sourceFile')}</label>
			<input id="w-src-file" type="file" accept=".txt,.docx,.pdf" bind:files />
		</div>
	{:else}
		<div class="field">
			<label for="w-src-url">{t('studio.sourceUrl')}</label>
			<input id="w-src-url" type="url" bind:value={url} placeholder="https://" onkeydown={enter} />
			<span class="muted">{t('studio.linkNote')}</span>
		</div>
		{#if features.multimedia}
			<label class="check film"><input type="checkbox" bind:checked={isVideo} /> {t('studio.videoToggle')}</label>
			{#if isVideo}
				<VideoFields bind:draft={video} id="w-src-video" />
				{#if videoBad}<p class="notice warn">{t('studio.videoBadTime')}</p>{/if}
			{/if}
		{/if}
	{/if}
	<p class="muted">{t('studio.noStudentData')}</p>
	<div class="actions">
		<button type="button" class="btn" onclick={save} disabled={busy || !ready}>{t('studio.saveSource')}</button>
		<button type="button" class="btn secondary" onclick={oncancel} disabled={busy}>{t('common.cancel')}</button>
	</div>
</div>

<style>
	.add { border: 1px solid var(--border); border-radius: var(--radius); padding: 0.85rem 1rem; }
	.kinds { display: flex; flex-wrap: wrap; gap: 0.35rem 1.25rem; margin-bottom: 0.75rem; }
	.check { display: flex; gap: 0.4rem; align-items: center; }
	.film { margin-bottom: 0.75rem; }
	.actions { display: flex; gap: 0.75rem; flex-wrap: wrap; }
</style>
