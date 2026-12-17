<script lang="ts">
	import { onMount } from 'svelte';
	import { api } from '#lib/api.ts';
	import { apiHref } from '#lib/demo.ts';
	import { errorText } from '#lib/errors.ts';
	import type { HomeworkView, Review, ReviewRow } from '#lib/homework.ts';
	import { fmtStamp, t } from '#lib/i18n/translations.ts';
	import WorkGrade from './WorkGrade.svelte';

	/**
	 * Phase 23 Stage 2, step H5: the pupils' work on one homework - by register number, with what
	 * is handed in, returned or still being written, and who has not started; one work at a time in
	 * the grade form beside the list; and the CSV for the e-register.
	 */
	let { classId, hid, hw, oncount }: { classId: string; hid: string; hw: HomeworkView; oncount?: (n: number) => void } = $props();

	const base = $derived(`/api/classes/${classId}/homework/${hid}`);
	let review = $state<Review | null>(null);
	let selected = $state<string | null>(null);
	let dirty = $state(false);
	let error = $state('');

	const current = $derived(review?.items.find((r) => r.id === selected) ?? null);
	const done = $derived(review?.items.filter((r) => r.submitted_at).length ?? 0);
	const returned = $derived(review?.items.filter((r) => r.returned_at).length ?? 0);
	const all = $derived((review?.items.length ?? 0) + (review?.missing.length ?? 0));

	onMount(async () => {
		try {
			review = await api<Review>('GET', `${base}/work`);
			oncount?.(review.items.length);
			// The first work waiting for a grade, else the first handed in.
			selected =
				review.items.find((r) => r.submitted_at && !r.returned_at)?.id ?? review.items.find((r) => r.submitted_at)?.id ?? null;
		} catch (e) {
			error = errorText(e);
		}
	});

	function choose(id: string) {
		if (id === selected || (dirty && !confirm(t('homework.unsavedGrade')))) return;
		dirty = false;
		selected = id;
	}

	function saved(r: ReviewRow) {
		if (review) review.items = review.items.map((i) => (i.id === r.id ? r : i));
	}

	function rowState(r: ReviewRow): string {
		if (r.returned_at) return t('homework.rowReturned');
		return r.submitted_at ? t('homework.rowSubmitted') : t('homework.rowStarted');
	}

	function rowPoints(r: ReviewRow): string {
		if (!r.submitted_at) return '';
		const got = r.task_notes?.total ?? r.auto_points;
		return ` · ${t('homework.rowPoints', { got, max: r.max_points })}`;
	}
</script>

{#if review}
	<div class="review">
		<div class="top">
			<p>{t('homework.reviewSummary', { done, all, returned })}</p>
			<a class="btn secondary" href={apiHref(`${base}/csv`)} download title={t('homework.csvHint')}>{t('homework.csv')}</a>
		</div>
		{#if !review.items.length}
			<p class="muted">{t('homework.noWork')}</p>
		{:else}
			<div class="cols">
				<nav class="works" aria-label={t('homework.tabWork', { n: review.items.length })}>
					<ul>
						{#each review.items as r (r.id)}
							<li>
								<button type="button" class:on={r.id === selected} aria-current={r.id === selected} onclick={() => choose(r.id)}>
									<strong>{t('homework.pupilNo', { n: r.number })}</strong>
									<small class:todo={r.submitted_at && !r.returned_at}>
										{rowState(r)}{rowPoints(r)}{r.draft && !r.task_notes && !r.returned_at ? ` · ${t('homework.rowDraft')}` : ''}{r.own_tasks ? ` · ${t('homework.ownVersion')}` : ''}
									</small>
								</button>
							</li>
						{/each}
					</ul>
					{#if review.missing.length}
						<small class="muted">{t('homework.notStarted', { list: review.missing.join(', ') })}</small>
					{/if}
				</nav>
				<div class="detail">
					{#if current?.submitted_at}
						{#key current.id}
							<WorkGrade row={current} {hw} scale={review.scale} chat={review.chat} url={`${base}/work/${current.id}`} onsaved={saved} bind:dirty />
						{/key}
					{:else if current}
						<p class="notice warn">{t('homework.inProgress', { n: current.number, date: fmtStamp(current.due_at) })}</p>
					{:else}
						<p class="muted">{t('homework.chooseWork')}</p>
					{/if}
				</div>
			</div>
		{/if}
	</div>
{:else if error}
	<p class="notice error" role="alert">{error}</p>
{:else}
	<p class="muted">{t('common.loading')}</p>
{/if}

<style>
	.review { display: grid; gap: 0.8rem; }
	.top { display: flex; justify-content: space-between; align-items: center; gap: 0.6rem; flex-wrap: wrap; }
	.top p { margin: 0; }
	.cols { display: grid; grid-template-columns: 12rem 1fr; gap: 1rem; align-items: start; }
	.works { display: grid; gap: 0.5rem; position: sticky; top: 0.5rem; }
	.works ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 0.35rem; }
	.works button {
		width: 100%; display: grid; gap: 0.1rem; text-align: left; font: inherit; color: inherit; cursor: pointer;
		padding: 0.5rem 0.7rem; border: 1px solid var(--border); border-radius: var(--radius); background: var(--surface);
	}
	.works button:hover, .works button:focus-visible { border-color: var(--accent); }
	.works button.on { border-color: var(--accent); background: var(--accent-soft); }
	.works small { color: var(--muted); }
	.works small.todo { color: var(--accent); font-weight: 600; }
	@media (max-width: 760px) {
		.cols { grid-template-columns: 1fr; }
		.works { position: static; }
		.works ul { grid-template-columns: repeat(auto-fill, minmax(8.5rem, 1fr)); }
	}
</style>
