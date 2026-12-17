<script lang="ts">
	import { onMount } from 'svelte';
	import { api } from '#lib/api.ts';
	import CurriculumUpdateCard from '#lib/components/curriculum/CurriculumUpdateCard.svelte';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import { session } from '#lib/session.svelte.ts';
	import type { CurriculumUpdate } from '#lib/types.ts';

	// Phase 10: pending podstawa programowa updates of the user's classes (admin: whole school).
	let updates = $state<CurriculumUpdate[] | null>(null);
	let error = $state('');

	onMount(async () => {
		if (!session.me) return;
		try {
			updates = await api<CurriculumUpdate[]>('GET', '/api/curriculum/updates');
		} catch (e) {
			// Demo data recorded before Phase 10 has no updates file: nothing to review.
			if (STATIC_DEMO) updates = [];
			else error = errorText(e);
		}
	});

	const done = (id: string) => (updates = (updates ?? []).filter((u) => u.id !== id));
	const fail = (e: unknown) => (error = errorText(e));
</script>

{#if session.me}
	<section class="card">
		<h1>{t('curriculum.title')}</h1>
		<p class="lead">{t('curriculum.lead')}</p>
		<a href={to('/studio')}>{t('curriculum.back')}</a>
	</section>
	{#if error}
		<div class="notice error">{error}</div>
	{/if}
	{#if !updates}
		{#if !error}<p class="muted">{t('common.loading')}</p>{/if}
	{:else if updates.length === 0}
		<p class="muted">{t('curriculum.empty')}</p>
	{:else}
		{#each updates as u (u.id)}
			<CurriculumUpdateCard update={u} ondone={done} onfail={fail} />
		{/each}
	{/if}
{/if}
