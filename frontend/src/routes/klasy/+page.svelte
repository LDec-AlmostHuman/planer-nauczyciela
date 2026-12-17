<script lang="ts">
	import { to } from '#lib/paths.ts';
	import { onMount } from 'svelte';
	import { api } from '#lib/api.ts';
	import { subjectOf, yearLabel } from '#lib/catalog.ts';
	import { groupBySchool, splitArchived } from '#lib/class-year.ts';
	import LockedNotice from '#lib/components/LockedNotice.svelte';
	import CurriculumBanner from '#lib/components/curriculum/CurriculumBanner.svelte';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { session } from '#lib/session.svelte.ts';
	import { hasAccess } from '#lib/types.ts';

	type Item = {
		id: string;
		title: string;
		subject?: string;
		subject_name?: string | null;
		school_year?: string;
		archived?: boolean;
		school_name?: string | null;
	};
	let items = $state<Item[]>([]);
	// Phase 24 D: archived classes under "Archiwum", folded.
	const lists = $derived(splitArchived(items));
	// Phase 24 E: by school, when the classes are in more than one.
	const bySchool = $derived(groupBySchool(lists.active));
	let error = $state('');

	const licence = $derived(session.me?.licence ?? null);
	const role = $derived(session.me?.user.role);
	const canCreate = $derived(hasAccess(licence) && (role === 'teacher' || role === 'school_admin'));

	onMount(async () => {
		if (!session.me) return;
		try {
			items = (await api<{ items: Item[] }>('GET', '/api/dashboard')).items;
		} catch (e) {
			error = errorText(e);
		}
	});
</script>

{#if session.me}
	{#if licence && !hasAccess(licence)}
		<LockedNotice {licence} isAdmin={session.me.user.role === 'school_admin'} />
	{:else}
		<CurriculumBanner />
	{/if}
	<section class="card">
		<p class="lead">{t('dashboard.hello', { name: session.me.user.full_name })}</p>
		<div class="head">
			<h1>{t('dashboard.title')}</h1>
			{#if canCreate}<a class="btn" href={to('/classes/new')}>{t('classes.newButton')}</a>{/if}
		</div>
		<p class="muted">{t('dashboard.lead')}</p>
		{#if error}
			<div class="notice error">{error}</div>
		{:else if items.length === 0}
			<p class="muted">{t('dashboard.empty')}</p>
		{:else}
			{#if bySchool.length > 1}
				{#each bySchool as g (g.school)}
					<h2 class="school">{g.school ?? t('classes.noSchool')}</h2>
					<ul class="list">
						{#each g.items as item (item.id)}{@render row(item)}{/each}
					</ul>
				{/each}
			{:else if lists.active.length}
				<ul class="list">
					{#each lists.active as item (item.id)}{@render row(item)}{/each}
				</ul>
			{/if}
			{#if lists.archived.length}
				<details class="archive">
					<summary>{t('classes.archiveSection', { n: lists.archived.length })}</summary>
					<ul class="list">
						{#each lists.archived as item (item.id)}{@render row(item)}{/each}
					</ul>
				</details>
			{/if}
		{/if}
	</section>
{/if}

{#snippet row(item: Item)}
	<li>
		<a href={to(`/classes/${item.id}`)}>{item.title} - {subjectOf(item)}</a>
		<span class="muted">{item.school_year ? yearLabel(item.school_year) : ''}</span>
	</li>
{/snippet}

<style>
	.archive { margin-top: 1rem; }
	.school { font-size: 1rem; margin: 1rem 0 0.25rem; }
	.head { display: flex; flex-wrap: wrap; gap: 0.5rem 1rem; align-items: baseline; justify-content: space-between; }
</style>
