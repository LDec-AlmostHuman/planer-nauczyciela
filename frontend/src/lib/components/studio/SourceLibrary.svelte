<script lang="ts">
	import { onMount } from 'svelte';
	import { api, ApiError } from '#lib/api.ts';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { features, loadFeatures } from '#lib/features.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { label } from '#lib/studio.ts';
	import { videoSummary, videoWarning } from '#lib/studio-media.ts';
	import type { TeacherSource } from '#lib/studio-types.ts';
	import SourceAdd from './SourceAdd.svelte';
	import VideoEdit from './VideoEdit.svelte';

	/** The teacher's saved sources as a checklist, plus adding a new one inline. */
	let {
		selected = $bindable(),
		subject,
		onfail
	}: {
		selected: string[];
		/** Phase 27: sources used in this subject are listed first, the others folded. */
		subject: string;
		onfail: (e: unknown) => void;
	} = $props();

	let sources = $state<TeacherSource[] | null>(null);
	let adding = $state(false);
	/** Source whose film details are open (Phase 12, CR-03). */
	let editingVideo = $state<string | null>(null);
	/** Phase 27 (the pilot teacher's tests 3 and 4: "Ciągle pojawia się źródło Inwokacja"): kept in view -
	 * chosen when the list opened or added now, so unticking does not make a row jump away. */
	let pinned = $state<string[]>([...selected]);
	const near = $derived((sources ?? []).filter((s) => pinned.includes(s.id) || s.subjects?.includes(subject)));
	const others = $derived((sources ?? []).filter((s) => !near.includes(s)));
	const canEditVideo = $derived(features.multimedia && !STATIC_DEMO);

	onMount(async () => {
		loadFeatures();
		try {
			sources = await api<TeacherSource[]>('GET', '/api/studio/sources');
		} catch (e) {
			sources = [];
			if (!(STATIC_DEMO && e instanceof ApiError && e.code === 'not_found')) onfail(e);
		}
	});

	/** A new source is added to the library and chosen for this lesson. */
	function added(s: TeacherSource) {
		sources = [s, ...(sources ?? [])];
		selected = [...selected, s.id];
		pinned = [...pinned, s.id];
		adding = false;
	}

	function videoSaved(s: TeacherSource) {
		sources = (sources ?? []).map((x) => (x.id === s.id ? { ...s, subjects: x.subjects } : x));
		editingVideo = null;
	}
</script>

{#snippet list(items: TeacherSource[])}
	<ul class="list">
		{#each items as s (s.id)}
			<li>
				<div class="row">
					<label class="check">
						<input type="checkbox" value={s.id} bind:group={selected} />
						<span class="name">{s.title}</span>
					</label>
					<span class="badge">{label('srcKind', s.kind)}</span>
				</div>
				{#if s.kind === 'link' && (s.video || canEditVideo)}
					{@const warning = s.video ? videoWarning(s.video) : null}
					<div class="film">
						{#if s.video}
							<span class="muted">{videoSummary(s.video)}</span>
							{#if warning}<span class="badge warn">{warning}</span>{/if}
						{/if}
						{#if canEditVideo && editingVideo !== s.id}
							<button type="button" class="btn secondary" onclick={() => (editingVideo = s.id)}>{t('studio.videoEdit')}</button>
						{/if}
					</div>
					{#if editingVideo === s.id}
						<VideoEdit source={s} onsaved={videoSaved} oncancel={() => (editingVideo = null)} {onfail} />
					{/if}
				{/if}
			</li>
		{/each}
	</ul>
{/snippet}

<fieldset>
	<legend>{t('studio.sources')}</legend>
	{#if !sources}
		<p class="muted">{t('common.loading')}</p>
	{:else if sources.length === 0}
		<p class="muted">{t('studio.sourcesEmpty')}</p>
	{:else}
		{#if near.length}
			{@render list(near)}
		{:else}
			<p class="muted">{t('studio.sourcesNoneHere')}</p>
		{/if}
		{#if others.length}
			<details class="others">
				<summary>{t('studio.sourcesOther', { n: others.length })}</summary>
				{@render list(others)}
			</details>
		{/if}
	{/if}
	{#if adding}
		<SourceAdd onadded={added} oncancel={() => (adding = false)} {onfail} />
	{:else}
		<button type="button" class="btn secondary" onclick={() => (adding = true)}>{t('studio.addSource')}</button>
	{/if}
</fieldset>

<style>
	fieldset { border: none; padding: 0; margin: 0 0 1rem; min-width: 0; }
	legend { font-size: 0.9rem; color: var(--muted); padding: 0; margin-bottom: 0.3rem; }
	.others { margin-bottom: 0.75rem; }
	.others summary { cursor: pointer; }
	.list { margin-bottom: 0.75rem; }
	.list li { padding: 0.45rem 0; display: block; }
	.row { display: flex; justify-content: space-between; gap: 1rem; align-items: center; }
	.check { display: flex; gap: 0.5rem; align-items: center; min-width: 0; }
	.name { overflow-wrap: anywhere; }
	.film { display: flex; flex-wrap: wrap; gap: 0.35rem 0.75rem; align-items: center; padding: 0.25rem 0 0 1.6rem; }
	.film .badge.warn { white-space: normal; }
	.film .btn { padding: 0.2rem 0.65rem; font-size: 0.85rem; }
</style>
