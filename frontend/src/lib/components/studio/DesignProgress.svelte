<script lang="ts">
	import { jobErrorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import { currentStudioJob, jobName, label } from '#lib/studio.ts';
	import type { StudioJob } from '#lib/studio-types.ts';
	import LiveProgress from '../LiveProgress.svelte';

	let {
		jobs,
		ahead = [],
		busy = false,
		onstop
	}: {
		jobs: StudioJob[];
		/** Phase 27 (the pilot teacher: "Asystent mocno zwolnił"): other lessons the assistant does first. */
		ahead?: { design_id: string; topic: string; jobs: number }[];
		busy?: boolean;
		/** Phase 27: take back the tasks that still wait. */
		onstop?: () => void;
	} = $props();

	const waiting = $derived(jobs.some((j) => j.status === 'queued'));

	const done = $derived(jobs.filter((j) => j.status === 'done').length);
	const failed = $derived(jobs.filter((j) => j.status === 'failed'));
	const current = $derived(currentStudioJob(jobs));
	// 2026-11-10: what the assistant writes now and the time left.
	const running = $derived(jobs.find((j) => j.status === 'running') ?? null);
	const materialJobs = $derived(jobs.filter((j) => j.stage === 'material'));

	const stage = $derived.by(() => {
		if (!current) return '';
		if (current.status === 'queued' && done === 0) return t('studio.stageQueued');
		if (current.stage === 'proposal') return t('studio.stageProposal');
		if (current.stage === 'questions') return t('studio.stageQuestions');
		if (current.stage === 'review') return t('studio.stageReview');
		if (current.stage === 'item') return t('studio.stageItem', { name: label('kind', current.kind ?? '') });
		const i = materialJobs.findIndex((j) => j.id === current.id) + 1;
		return t('studio.stageMaterial', { name: label('kind', current.kind ?? ''), i, n: materialJobs.length });
	});
</script>

<div class="progress">
	{#if current}
		<h2>{t('studio.progressTitle')}</h2>
		<p>{stage}</p>
		{#if running}<LiveProgress id={running.id} />{/if}
		<progress max={jobs.length} value={done}></progress>
		<p class="muted">{t('studio.progressCount', { done, all: jobs.length })}</p>
		{#if ahead.length}
			<div class="notice">
				<p>{t('studio.aheadTitle')}</p>
				<ul>
					{#each ahead as a (a.design_id)}
						<li><a href={to(`/studio/${a.design_id}`)}>{t('studio.aheadItem', { topic: a.topic, n: a.jobs })}</a></li>
					{/each}
				</ul>
				<p class="muted">{t('studio.aheadHint')}</p>
			</div>
		{/if}
		{#if waiting && onstop}
			<div class="stop">
				<button type="button" class="btn secondary" onclick={onstop} disabled={busy}>{t('studio.stop')}</button>
				<small class="muted">{t('studio.stopHint')}</small>
			</div>
		{/if}
	{/if}
	{#if failed.length}
		<div class="notice error">
			{#if !current}<p>{t(failed.some((j) => j.stage === 'material') ? 'studio.failedMaterials' : 'studio.failedHint')}</p>{/if}
			<ul>
				{#each failed as j (j.id)}
					<li>{t('studio.jobFailed', { job: jobName(j), error: jobErrorText(j.error, true, j.stage) })}</li>
				{/each}
			</ul>
		</div>
	{/if}
</div>

<style>
	.progress { display: grid; gap: 0.5rem; margin-top: 0.5rem; }
	.progress p, .progress h2 { margin: 0; }
	progress { width: 100%; height: 0.75rem; accent-color: var(--accent); }
	.stop { display: flex; flex-wrap: wrap; gap: 0.4rem 0.75rem; align-items: center; }
	ul { margin: 0.25rem 0 0; padding-left: 1.25rem; }
</style>
