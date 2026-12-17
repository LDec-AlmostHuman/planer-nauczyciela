<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import { api, ApiError } from '#lib/api.ts';
	import { subjectOf } from '#lib/catalog.ts';
	import LockedNotice from '#lib/components/LockedNotice.svelte';
	import Columns from '#lib/components/report/Columns.svelte';
	import ReportLessons from '#lib/components/report/ReportLessons.svelte';
	import ReportSummary from '#lib/components/report/ReportSummary.svelte';
	import ReportWorks from '#lib/components/report/ReportWorks.svelte';
	import { errorText } from '#lib/errors.ts';
	import { features, loadFeatures } from '#lib/features.svelte.ts';
	import { fmtDate, fmtDay, fmtStamp, t, type TKey } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import { PREF_KEYS } from '#lib/pupil-class.ts';
	import { minutes, scored, weeks, type Column, type PupilReport } from '#lib/report.ts';
	import { session } from '#lib/session.svelte.ts';
	import type { ClassData } from '#lib/types.ts';

	/**
	 * Phase 23 Stage 3, step A4 (the user, 2026-12-12): a page per pupil - the summary "jak się
	 * uczy", what helps, the time in lessons and the results over time, the lessons and the works;
	 * printable. The class's own teacher only; a pupil is a register number.
	 */
	const id = $derived(page.params.id ?? '');
	const number = $derived(page.params.number ?? '');
	const url = $derived(`/api/classes/${id}/profiles/${number}/report`);

	let cls = $state<ClassData | null>(null);
	let report = $state<PupilReport | null>(null);
	let loaded = $state(false);
	let locked = $state(false);
	let error = $state('');
	let now = $state('');

	const chosen = $derived(PREF_KEYS.filter((k) => report?.choices?.[k]).map((k) => t(`pupilClass.pref_${k}` as TKey)));

	const time = $derived.by<Column[]>(() => {
		const all = weeks(report?.time ?? []);
		const max = Math.max(...all.map((w) => w.seconds), 1);
		return all.map((w) => {
			const text = w.seconds > 0 && w.seconds < 60 ? '<1' : String(minutes(w.seconds));
			const said = w.seconds > 0 && w.seconds < 60 ? t('report.under') : t('report.min', { n: minutes(w.seconds) });
			return { label: fmtDay(w.week), share: w.seconds / max, text, title: t('report.weekTitle', { day: fmtDate(w.week), text: said }) };
		});
	});

	const results = $derived(
		scored(report?.works ?? [])
			.slice(-8)
			.map<Column>((w) => {
				// By day, like the time beside it: titles ("Sprawdzian - ...") all start the same.
				const day = fmtStamp(w.submitted_at ?? w.given_at).split('\u00a0')[0];
				return {
					label: day.split('.').slice(0, 2).join('.'),
					share: w.percent / 100,
					text: `${w.percent}%`,
					title: t('report.resultTitle', { title: w.title, day, points: w.points, max: w.max })
				};
			})
	);

	onMount(async () => {
		await loadFeatures();
		if (!features.adaptation) return;
		try {
			[cls, report] = await Promise.all([api<ClassData>('GET', `/api/classes/${id}`), api<PupilReport>('GET', url)]);
			now = new Date().toISOString();
		} catch (e) {
			if (e instanceof ApiError && e.status === 423) locked = true;
			else error = errorText(e);
		} finally {
			loaded = true;
		}
	});
</script>

<svelte:head><title>{t('report.title', { n: number })}</title></svelte:head>

<div class="pupil-report stack">
	{#if !features.loaded}
		<p class="muted">{t('common.loading')}</p>
	{:else if !features.adaptation}
		<p class="notice">{t('common.featureDisabled')}</p>
		<a href={to(`/classes/${id}`)}>{t('report.back')}</a>
	{:else if locked && session.me?.licence}
		<LockedNotice licence={session.me.licence} isAdmin={session.me.user.role === 'school_admin'} />
	{:else if !loaded}
		<p class="muted">{t('common.loading')}</p>
	{:else if !cls || !report}
		<div class="notice error" role="alert">{error || t('common.errorGeneric')}</div>
		<a href={to(`/classes/${id}`)}>{t('report.back')}</a>
	{:else}
		<header>
			<p class="nav"><a href={to(`/classes/${id}`)}>{t('report.back')}</a></p>
			<div class="top">
				<h1>{t('report.title', { n: report.number })}</h1>
				<button type="button" class="btn secondary" onclick={() => window.print()}>{t('report.print')}</button>
			</div>
			<p class="meta">{[cls.name, subjectOf(cls), t('report.asOf', { date: fmtStamp(now) })].join(' · ')}</p>
			<p class="muted">{t('report.lead')} {t('report.privacy')}</p>
		</header>

		<ReportSummary {report} {url} onreport={(r) => (report = r)} />

		<section class="card helps" aria-labelledby="helps-title">
			<h2 id="helps-title">{t('report.needsTitle')}</h2>
			{#if report.needs.length}
				<ul class="tags">
					{#each report.needs as n (n)}<li class="badge">{t(`adaptation.need_${n}` as TKey)}</li>{/each}
				</ul>
			{:else}
				<p class="muted">{t('report.needsNone')}</p>
			{/if}
			{#if report.note}<p>{t('report.noteLine', { note: report.note })}</p>{/if}
			{#if chosen.length}<p>{t('adaptation.pupilChose', { list: chosen.join(', ') })}</p>{/if}
		</section>

		{#if time.length || results.length}
			<div class="charts">
				{#if time.length}
					<section class="card" aria-labelledby="time-title">
						<h2 id="time-title">{t('report.timeTitle')}</h2>
						<Columns items={time} name={t('report.timeTitle')} />
					</section>
				{/if}
				{#if results.length}
					<section class="card" aria-labelledby="results-title">
						<h2 id="results-title">{t('report.resultsTitle')}</h2>
						<Columns items={results} name={t('report.resultsTitle')} />
					</section>
				{/if}
			</div>
		{/if}

		<ReportLessons {report} />
		<ReportWorks {report} classId={id} />
	{/if}
</div>

<style>
	/* A wide table scrolls in its card; without this it widened the whole page on a phone. */
	.pupil-report { grid-template-columns: minmax(0, 1fr); min-width: 0; }
	header p { margin: 0; }
	header { display: grid; gap: 0.35rem; }
	.top { display: flex; justify-content: space-between; align-items: center; gap: 0.75rem; flex-wrap: wrap; }
	.top h1 { margin: 0; }
	.helps { display: grid; gap: 0.5rem; }
	.helps h2, .helps p { margin: 0; }
	.tags { list-style: none; margin: 0; padding: 0; display: flex; gap: 0.4rem; flex-wrap: wrap; }
	.charts { display: grid; gap: 1rem; grid-template-columns: repeat(auto-fit, minmax(min(100%, 20rem), 1fr)); }
	@media print {
		/* Only while this page is open: its print has no app header and no buttons, black on white. */
		:global(body:has(.pupil-report)) { --bg: #fff; --surface: #fff; --text: #000; --muted: #444; --border: #999; --accent: #1f4f42; --accent-soft: #eef3f0; background: #fff; color: #000; }
		:global(body:has(.pupil-report) .app-root > header), .nav, .top .btn { display: none; }
		:global(body:has(.pupil-report) main.page) { max-width: none; padding: 0; }
		.pupil-report :global(.card) { box-shadow: none; padding: 0.6rem 0; border: 0; border-top: 1px solid #999; border-radius: 0; }
		.helps, .charts { break-inside: avoid; }
	}
</style>
