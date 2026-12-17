<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import { api, ApiError } from '#lib/api.ts';
	import AssessmentsTab from '#lib/components/grading/AssessmentsTab.svelte';
	import GradesSummary from '#lib/components/grading/GradesSummary.svelte';
	import LockedNotice from '#lib/components/LockedNotice.svelte';
	import { subjectOf } from '#lib/catalog.ts';
	import { errorText } from '#lib/errors.ts';
	import { features, loadFeatures } from '#lib/features.svelte.ts';
	import type { Assessment, Scale } from '#lib/grading-types.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import type { Student } from '#lib/roster-types.ts';
	import { session } from '#lib/session.svelte.ts';
	import type { ClassData } from '#lib/types.ts';

	// Phase 12 (CR-02): grades of one class - assessments, entries, summary, CSV.
	// COMPLIANCE-REVIEW: CR-02 - no AI; missing data is a state, never 0; knowledge and
	// participation are kept apart.
	const id = $derived(page.params.id ?? '');
	let cls = $state<ClassData | null>(null);
	let scale = $state<Scale | null>(null);
	let students = $state<Student[]>([]);
	let assessments = $state<Assessment[]>([]);
	let loaded = $state(false);
	let tab = $state<'list' | 'summary'>('list');
	let locked = $state(false);
	let error = $state('');

	function fail(e: unknown) {
		if (e instanceof ApiError && e.status === 423) locked = true;
		else error = errorText(e);
	}

	onMount(async () => {
		await loadFeatures();
		if (!features.grading) return;
		try {
			[cls, scale, students, assessments] = await Promise.all([
				api<ClassData>('GET', `/api/classes/${id}`),
				api<Scale | null>('GET', '/api/grading/scale').catch(() => null),
				api<Student[]>('GET', `/api/classes/${id}/students`),
				api<Assessment[]>('GET', `/api/classes/${id}/assessments`)
			]);
		} catch (e) {
			fail(e);
		} finally {
			loaded = true;
		}
	});
</script>

{#if !features.loaded}
	<p class="muted">{t('common.loading')}</p>
{:else if !features.grading}
	<p class="notice">{t('common.featureDisabled')}</p>
	<a href={to(`/classes/${id}`)}>{t('grading.back')}</a>
{:else if locked && session.me?.licence}
	<LockedNotice licence={session.me.licence} isAdmin={session.me.user.role === 'school_admin'} />
{:else if !loaded}
	<p class="muted">{t('common.loading')}</p>
{:else if !cls}
	<div class="notice error">{error || t('common.errorGeneric')}</div>
	<a href={to(`/classes/${id}`)}>{t('grading.back')}</a>
{:else}
	<section class="card">
		<h1>{t('grading.title')} - {cls.name} <span class="muted">{subjectOf(cls)}</span></h1>
		<p class="lead">{t('grading.lead')}</p>
		<p class="muted">{t('grading.noAi')}</p>
		<a href={to(`/classes/${id}`)}>{t('grading.back')}</a>
	</section>
	{#if error}<div class="notice error">{error}</div>{/if}
	{#if !scale}<p class="notice warn">{t('grading.errNoScale')}</p>{/if}
	{#if !students.length}<p class="notice warn">{t('grading.noStudents')}</p>{/if}
	<section class="card">
		<div class="tabs" role="tablist">
			<button type="button" role="tab" aria-selected={tab === 'list'} class={tab === 'list' ? 'btn' : 'btn secondary'} onclick={() => (tab = 'list')}>
				{t('grading.tabAssessments')}
			</button>
			<button type="button" role="tab" aria-selected={tab === 'summary'} class={tab === 'summary' ? 'btn' : 'btn secondary'} onclick={() => (tab = 'summary')}>
				{t('grading.tabSummary')}
			</button>
		</div>
		<div role="tabpanel">
			{#if tab === 'list'}
				<AssessmentsTab classId={id} bind:assessments {students} {scale} onfail={fail} />
			{:else}
				<GradesSummary classId={id} onfail={fail} />
			{/if}
		</div>
	</section>
{/if}

<style>
	.tabs { display: flex; flex-wrap: wrap; gap: 0.4rem; margin-bottom: 1rem; }
	.tabs .btn { padding: 0.35rem 0.85rem; }
</style>
