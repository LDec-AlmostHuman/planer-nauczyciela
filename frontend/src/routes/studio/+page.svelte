<script lang="ts">
	import { onMount } from 'svelte';
	import { api, ApiError } from '#lib/api.ts';
	import CurriculumBanner from '#lib/components/curriculum/CurriculumBanner.svelte';
	import LockedNotice from '#lib/components/LockedNotice.svelte';
	import StudioClassCard from '#lib/components/studio/StudioClassCard.svelte';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import { session } from '#lib/session.svelte.ts';
	import { groupByClass, type ClassGroup } from '#lib/studio-home.ts';
	import type { DesignSummary } from '#lib/studio-types.ts';
	import { hasAccess, type ClassSummary } from '#lib/types.ts';

	/** Phase 16 (the pilot teacher): the first page - every class with its latest topic, topics and archive. */
	let groups = $state<ClassGroup[] | null>(null);
	let locked = $state(false);
	let error = $state('');

	const licence = $derived(session.me?.licence ?? null);
	const isAdmin = $derived(session.me?.user.role === 'school_admin');
	const canCreate = $derived(hasAccess(licence));

	onMount(async () => {
		try {
			const [designs, classes] = await Promise.all([
				api<DesignSummary[]>('GET', '/api/studio/designs').catch((e) => {
					// The static demo may have no recorded lessons: show the classes only.
					if (STATIC_DEMO && e instanceof ApiError && e.code === 'not_found') return [] as DesignSummary[];
					throw e;
				}),
				api<ClassSummary[]>('GET', '/api/classes')
			]);
			// A school admin's class list covers the whole school: show only classes with own lessons.
			const all = groupByClass(designs, classes);
			groups = isAdmin ? all.filter((g) => g.latest) : all;
		} catch (e) {
			if (e instanceof ApiError && e.status === 423) locked = true;
			else error = errorText(e);
		}
	});
</script>

{#if session.me}
	{#if (locked || (licence && !hasAccess(licence))) && licence}
		<LockedNotice {licence} {isAdmin} />
	{:else}
		<CurriculumBanner />
		<section class="card">
			<div class="head">
				<h1>{t('studio.title')}</h1>
				<a class="btn big" href={to('/studio/new')}>{t('studio.newLesson')}</a>
			</div>
			<p class="lead">{t('studio.lead')}</p>
			{#if error}<div class="notice error">{error}</div>{/if}
		</section>
		{#if !groups && !error}
			<p class="muted">{t('common.loading')}</p>
		{:else if groups && groups.length === 0}
			<p class="muted">{t('studio.homeNoClasses')}</p>
		{:else if groups}
			{#each groups as g (g.classId ?? 'quick')}
				<StudioClassCard group={g} {canCreate} />
			{/each}
		{/if}
	{/if}
{/if}

<style>
	.head { display: flex; flex-wrap: wrap; gap: 0.5rem 1rem; align-items: center; justify-content: space-between; margin-bottom: 0.5rem; }
	.head h1 { margin: 0; }
	.big { font-size: 1.05rem; padding: 0.65rem 1.4rem; }
</style>
