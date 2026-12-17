<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import VersionPreview from '#lib/components/versions/VersionPreview.svelte';
	import VersionsList from '#lib/components/versions/VersionsList.svelte';
	import { errorText } from '#lib/errors.ts';
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import type { VersionsView } from '#lib/versions.ts';
	import { getVersions, lessonVersions } from '#lib/versions-api.ts';

	/**
	 * Phase 23 Stage 3, step A3 (the user, 2026-12-12: "one version per pupil"; "the teacher sees
	 * them in a list and approves each or 'Zatwierdź wszystkie'"): "Wersje dla uczniów" of a shared
	 * lesson; the list itself is `VersionsList` (shared with a homework's versions, step A5).
	 */
	const id = $derived(page.params.id ?? '');
	const base = $derived(lessonVersions(id));

	let view = $state<VersionsView | null>(null);
	let error = $state('');

	const kinds = $derived(
		view?.kinds.length ? view.kinds.map((k) => t(`versions.kind_${k}` as TKey)).join(', ') : t('versions.kindsNone')
	);

	onMount(async () => {
		try {
			view = await getVersions(base);
		} catch (e) {
			error = errorText(e);
		}
	});
</script>

<svelte:head><title>{t('versions.title')}</title></svelte:head>

<main class="page stack">
	<nav class="back" aria-label={t('versions.back')}>
		<a href={to(`/studio/${id}`)}>← {t('versions.back')}</a>
		{#if view}<a href={to(`/classes/${view.class_id}`)}>{t('versions.backClass')}</a>{/if}
	</nav>
	{#if error}<p class="notice error" role="alert">{error}</p>{/if}
	{#if view}
		<header>
			<h1>{t('versions.title')}</h1>
			<p class="topic">{view.topic}</p>
			<p class="muted">{t('versions.lead', { kinds })}</p>
		</header>
		{#if !view.pupils.length}
			<p class="notice">{t('versions.none')}</p>
		{:else}
			{#if !view.shared}<p class="notice warn">{t('versions.notShared')}</p>{/if}
			<VersionsList {base} bind:view allowed={view.shared}>
				{#snippet preview(p)}<VersionPreview {base} number={p.number} id={p.version?.id ?? ''} />{/snippet}
			</VersionsList>
		{/if}
	{:else if !error}
		<p class="muted">{t('common.loading')}</p>
	{/if}
</main>

<style>
	.back { display: flex; gap: 1rem; flex-wrap: wrap; }
	header { display: grid; gap: 0.35rem; }
	header h1, header p { margin: 0; }
	.topic { font-size: 1.1rem; font-weight: 600; overflow-wrap: anywhere; }
</style>
