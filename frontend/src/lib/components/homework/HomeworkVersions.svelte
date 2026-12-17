<script lang="ts">
	import { untrack } from 'svelte';
	import TasksPreview from '#lib/components/versions/TasksPreview.svelte';
	import VersionsList from '#lib/components/versions/VersionsList.svelte';
	import { errorText } from '#lib/errors.ts';
	import type { HomeworkView } from '#lib/homework.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import { rowState, type HomeworkVersionsView, type VersionsView } from '#lib/versions.ts';
	import { getVersions, homeworkVersions } from '#lib/versions-api.ts';

	/**
	 * Phase 23 Stage 3, step A5 (the user, 2026-12-12: "the teacher checks each version before
	 * publishing"): the pupils' versions of a homework with "Dostosuj do uczniów" on, and who gets
	 * more time. `without` - pupils who would start with the class's tasks now ("Zadaj" says so).
	 */
	let {
		classId,
		hw,
		dirty,
		without = $bindable(0)
	}: { classId: string; hw: HomeworkView; dirty: boolean; without?: number } = $props();

	const base = $derived(homeworkVersions(classId, hw.id));
	let view = $state<VersionsView | null>(null);
	let moreTime = $state<number[]>([]);
	let error = $state('');

	// Saving may have taken tasks out of the versions: read again for each saved state.
	$effect(() => {
		void hw;
		untrack(load);
	});

	$effect(() => {
		without = view?.pupils.filter((p) => !p.started && rowState(p.version) !== 'approved').length ?? 0;
	});

	async function load() {
		error = '';
		try {
			const v = await getVersions<HomeworkVersionsView>(base);
			moreTime = v.more_time;
			view = v;
		} catch (e) {
			error = errorText(e);
		}
	}
</script>

<section class="adapted" aria-labelledby="hw-versions">
	<h2 id="hw-versions">{t('versions.title')}</h2>
	{#if error}<p class="notice error" role="alert">{error}</p>{/if}
	{#if view}
		{#if moreTime.length && hw.minutes}
			<p>
				{hw.extra_minutes
					? t('homework.moreTime', { list: moreTime.join(', '), n: hw.extra_minutes })
					: t('homework.moreTimeNone', { list: moreTime.join(', ') })}
			</p>
		{/if}
		{#if view.pupils.length}
			<p class="muted">{t('homework.versionsLead')}</p>
			{#if dirty}<p class="notice warn">{t('homework.versionsUnsaved')}</p>{/if}
			<VersionsList {base} bind:view allowed={!dirty}>
				{#snippet preview(p)}
					<TasksPreview {base} number={p.number} id={p.version?.id ?? ''} locked={p.started} />
				{/snippet}
			</VersionsList>
		{:else}
			<p class="notice">{t('homework.versionsNone')} <a href={to(`/classes/${classId}`)}>{t('versions.backClass')}</a></p>
		{/if}
	{:else if !error}
		<p class="muted">{t('common.loading')}</p>
	{/if}
</section>

<style>
	.adapted { display: grid; gap: 0.7rem; min-width: 0; }
	h2, p { margin: 0; }
</style>
