<script lang="ts">
	import { onMount } from 'svelte';
	import { api, apiUpload } from '#lib/api.ts';
	import { apiHref, STATIC_DEMO } from '#lib/demo.ts';
	import { fmtStamp, t } from '#lib/i18n/translations.ts';
	import RozkladImport from './RozkladImport.svelte';
	import RozkladPaste from './RozkladPaste.svelte';

	/**
	 * Phase 16 (the pilot teacher): the teacher's own rozkład materiału as a file - a scan, a photo or a
	 * document - kept with the class. `owner`: the class's teacher may add and delete.
	 */
	type ClassFile = { id: string; file_name: string; content_type: string; size: number; created_at: string };
	let {
		classId,
		owner,
		hasPlan,
		onimported,
		onfail
	}: {
		classId: string;
		owner: boolean;
		/** The class already has a plan (the import asks before replacing it). */
		hasPlan: boolean;
		onimported: () => void;
		onfail: (e: unknown) => void;
	} = $props();

	let files = $state<ClassFile[]>([]);
	let picked = $state<FileList | null>(null);
	/** Bumped after an upload: re-creates the file input so it no longer shows the sent file. */
	let inputRev = $state(0);
	let busy = $state(false);
	const base = $derived(`/api/classes/${classId}/files`);
	const ACCEPT = '.xlsx,.docx,.txt,.md,.csv,.pdf,.jpg,.jpeg,.png,.heic,.webp,.xls,.doc,.odt,.ods';

	onMount(async () => {
		try {
			files = await api<ClassFile[]>('GET', base);
		} catch {
			files = [];
		}
	});

	async function upload() {
		const f = picked?.[0];
		if (!f) return;
		busy = true;
		try {
			const form = new FormData();
			form.append('file', f);
			files = await apiUpload<ClassFile[]>(base, form);
			picked = null;
			inputRev += 1;
		} catch (e) {
			onfail(e);
		} finally {
			busy = false;
		}
	}

	async function remove(f: ClassFile) {
		if (!confirm(t('programme.filesConfirmDelete', { name: f.file_name }))) return;
		busy = true;
		try {
			await api('DELETE', `${base}/${f.id}`);
			files = files.filter((x) => x.id !== f.id);
		} catch (e) {
			onfail(e);
		} finally {
			busy = false;
		}
	}
</script>

<h3>{t('programme.filesTitle')}</h3>
<p class="muted">{t('programme.filesLead')}</p>
{#if files.length === 0}
	<p class="muted">{t('programme.filesEmpty')}</p>
{:else}
	<ul class="list">
		{#each files as f (f.id)}
			<li>
				<a href={apiHref(`${base}/${f.id}`)} download={f.file_name}>{f.file_name}</a>
				<span class="meta">
					<span class="muted">{fmtStamp(f.created_at)}</span>
					{#if owner && !STATIC_DEMO}
						<button type="button" class="btn secondary" onclick={() => remove(f)} disabled={busy}>{t('programme.filesDelete')}</button>
					{/if}
				</span>
			</li>
			{#if owner && !STATIC_DEMO}
				<li class="imp"><RozkladImport {classId} file={f} {hasPlan} {onimported} {onfail} /></li>
			{/if}
		{/each}
	</ul>
{/if}
{#if STATIC_DEMO}
	<p class="muted">{t('programme.filesDemo')}</p>
{:else if owner}
	<div class="add">
		{#key inputRev}
			<input type="file" accept={ACCEPT} bind:files={picked} aria-label={t('programme.filesAdd')} />
		{/key}
		<button type="button" class="btn" onclick={upload} disabled={busy || !picked?.length}>{t('programme.filesAdd')}</button>
	</div>
	<!-- Phase 22 (C4): or a table pasted from Excel or Word, checked before saving. -->
	<RozkladPaste {classId} {hasPlan} {onimported} {onfail} />
{/if}

<style>
	h3 { font-size: 1rem; margin: 1.25rem 0 0.25rem; }
	li { display: flex; gap: 0.4rem 1rem; justify-content: space-between; align-items: center; flex-wrap: wrap; overflow-wrap: anywhere; }
	.meta { display: flex; gap: 0.6rem; align-items: center; }
	.meta .btn { padding: 0.2rem 0.7rem; }
	.imp { display: block; border-top: none; padding-top: 0; }
	.add { display: flex; gap: 0.6rem; flex-wrap: wrap; align-items: center; margin-top: 0.5rem; }
	.add input { max-width: 100%; }
</style>
