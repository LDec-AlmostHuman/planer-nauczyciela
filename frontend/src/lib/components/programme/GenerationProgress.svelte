<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { currentJob, latestJobs } from '#lib/programme.ts';
	import type { Job, Unit } from '#lib/types.ts';
	import LiveProgress from '../LiveProgress.svelte';

	/** `units`: the outline (lesson counts of the units still queued, for the time left). */
	let { jobs: all, units = [] }: { jobs: Job[]; units?: Unit[] } = $props();

	// 2026-11-10: only the latest job of every step counts (a rerun keeps the old jobs).
	const jobs = $derived(latestJobs(all));
	const done = $derived(jobs.filter((j) => j.status === 'done').length);
	const unitJobs = $derived(jobs.filter((j) => j.stage === 'lessons' || j.stage === 'fill'));
	// Materials jobs are labelled by unit index: a rerun adds new jobs for the same units.
	const materialUnits = $derived(new Set(jobs.filter((j) => j.stage === 'materials').map((j) => j.unit_index)).size);
	// Phase 25 B6: the requirements of a plan moved onto the new podstawa, one job per dział.
	const requirementJobs = $derived(jobs.filter((j) => j.stage === 'requirements'));
	const failed = $derived(jobs.filter((j) => j.status === 'failed'));
	const current = $derived(currentJob(jobs));
	const running = $derived(jobs.find((j) => j.status === 'running') ?? null);
	const queuedLessons = $derived(
		unitJobs
			.filter((j) => j.status === 'queued')
			.reduce((n, j) => n + (units.find((u) => u.index === j.unit_index)?.lessons ?? 0), 0)
	);

	const stage = $derived.by(() => {
		if (!current) return '';
		if (current.status === 'queued' && done === 0) return t('programme.stageQueued');
		if (current.stage === 'outline') return t('programme.stageOutline');
		if (current.stage === 'materials') return t('materials.stage', { i: current.unit_index ?? '', n: materialUnits });
		if (current.stage === 'requirements') {
			const k = requirementJobs.findIndex((j) => j.id === current.id) + 1;
			return t('programme.stageRequirements', { i: k, n: requirementJobs.length });
		}
		const i = unitJobs.findIndex((j) => j.id === current.id) + 1;
		return t('programme.stageLessons', { i, n: unitJobs.length });
	});

	function jobName(j: Job): string {
		if (j.stage === 'outline') return t('programme.jobOutline');
		if (j.stage === 'materials') return t('materials.jobUnit', { i: j.unit_index ?? '' });
		if (j.stage === 'requirements') return t('programme.jobRequirements', { i: j.unit_index ?? '' });
		return t('programme.jobUnit', { i: j.unit_index ?? '' });
	}
</script>

<div class="progress">
	{#if current}
		<h2>{t('programme.progressTitle')}</h2>
		<p>{stage}</p>
		{#if running}<LiveProgress id={running.id} queued={queuedLessons} />{/if}
	{/if}
	{#if jobs.length}
		<progress max={jobs.length} value={done}></progress>
		<p class="muted">{t('programme.progressCount', { done, all: jobs.length })}</p>
	{/if}
	{#if failed.length}
		<div class="notice error">
			{#if !current}<p>{t('programme.failedHint')}</p>{/if}
			<ul>
				{#each failed as j (j.id)}
					<li>{t('programme.jobFailed', { job: jobName(j), error: j.error ?? '' })}</li>
				{/each}
			</ul>
		</div>
	{/if}
</div>

<style>
	.progress { display: grid; gap: 0.5rem; margin-bottom: 1rem; }
	.progress p, .progress h2 { margin: 0; }
	progress { width: 100%; height: 0.75rem; accent-color: var(--accent); }
	ul { margin: 0.25rem 0 0; padding-left: 1.25rem; }
</style>
