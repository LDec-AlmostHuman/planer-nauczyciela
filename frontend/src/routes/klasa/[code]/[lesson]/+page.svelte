<script lang="ts">
	import '#lib/pupil-page.css';
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import { api, ApiError } from '#lib/api.ts';
	import LearnChoice from '#lib/components/pupil/class/LearnChoice.svelte';
	import LessonActivity from '#lib/components/pupil/class/LessonActivity.svelte';
	import LessonPupil from '#lib/components/pupil/class/LessonPupil.svelte';
	import SelfCheck from '#lib/components/pupil/class/SelfCheck.svelte';
	import PupilMaterial from '#lib/components/pupil/page/PupilMaterial.svelte';
	import { errorText } from '#lib/errors.ts';
	import { fmtDate, t, type TKey } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import { CHECK_TAB, lessonTabs, normalizeCode } from '#lib/pupil-class.ts';
	import type { PublicLesson } from '#lib/pupil-class-types.ts';
	import { pupilKinds } from '#lib/pupil-page.ts';
	import { learn, saveLearn } from '#lib/pupil-prefs.svelte.ts';
	import { pupil, reportActivity } from '#lib/pupil-session.svelte.ts';
	import type { ExitTicketContent, Material } from '#lib/studio-types.ts';

	/**
	 * Phase 23 Stage 1 (the pilot teacher's prototype, the pupils' side): one shared lesson - tabs as the
	 * prototype's (notatka, przykłady, karta pracy, prezentacja, powtórka), drawn by the Phase 22 D
	 * components with `pupil-page.css`, then "Sprawdź, co potrafisz". "Jak chcesz się uczyć?"
	 * changes the page: the plain-language version first, the steps of every task, larger text,
	 * one part at a time. `?podglad` is the teacher's "Zobacz u ucznia" - not counted as a visit.
	 */
	type View = 'loading' | 'lesson' | 'missing' | 'busy' | 'error';
	type Part = Pick<Material, 'kind' | 'content'>;

	const code = $derived(normalizeCode(page.params.code ?? ''));
	const id = $derived(page.params.lesson ?? '');
	const preview = $derived(page.url.searchParams.has('podglad'));
	let lesson = $state<PublicLesson | null>(null);
	let view = $state<View>('loading');
	let error = $state('');
	let chosen = $state<string | null>(null);

	/** Whose lesson the page asked for last: a number, or nobody's (the class's). */
	let askedFor: number | null = null;

	const fetchLesson = (q: string) =>
		api<PublicLesson>('GET', `/api/public/class/${code}/lessons/${encodeURIComponent(id)}${q}`);

	// Phase 23 Stage 3 (A3): signing in brings the pupil's own version, signing out the class's -
	// the same visit (`again`), once per number.
	$effect(() => {
		if (!lesson?.adapts || preview || !pupil.loaded) return;
		const me = pupil.me?.number ?? null;
		if (me === askedFor) return;
		askedFor = me;
		fetchLesson('?again=true')
			.then((l) => (lesson = l))
			.catch(() => {});
	});

	onMount(async () => {
		if (!code) {
			view = 'missing';
			return;
		}
		try {
			const l = await fetchLesson(preview ? '?preview=true' : '');
			askedFor = l.pupil ?? null;
			lesson = l;
			view = 'lesson';
		} catch (e) {
			if (e instanceof ApiError && e.status === 404) view = 'missing';
			else if (e instanceof ApiError && e.status === 429) view = 'busy';
			else {
				error = errorText(e);
				view = 'error';
			}
		}
	});

	const parts = $derived((lesson?.materials ?? []) as Part[]);
	const kinds = $derived(parts.map((m) => m.kind));
	const review = $derived(parts.find((m) => m.kind === 'exit_ticket')?.content as ExitTicketContent | undefined);
	const canCheck = $derived(!!review && (!!review.check || !!review.checklist?.length));
	const hasAdapted = $derived(kinds.includes('adapted'));
	const tabs = $derived(lessonTabs(pupilKinds(kinds, false), hasAdapted, learn.plain, canCheck));
	const active = $derived(chosen && tabs.includes(chosen) ? chosen : (tabs[0] ?? ''));
	const at = $derived(tabs.indexOf(active));
	const part = $derived(parts.find((m) => m.kind === active));

	const tabName = (k: string) => (k === CHECK_TAB ? t('pupilClass.tab_check') : t(`pupilPage.kind_${k}` as TKey));

	function go(k: string) {
		chosen = k;
		document.getElementById('lesson-part')?.scrollIntoView({ block: 'start' });
	}

	/** Arrow keys move between the tabs (the ARIA tabs pattern). */
	function keys(e: KeyboardEvent) {
		const step = e.key === 'ArrowRight' ? 1 : e.key === 'ArrowLeft' ? -1 : 0;
		if (!step) return;
		e.preventDefault();
		const next = tabs[(at + step + tabs.length) % tabs.length];
		chosen = next;
		document.getElementById(`tab-${next}`)?.focus();
	}
</script>

<svelte:head><title>{lesson?.topic ?? t('pupilClass.pageTitle')}</title></svelte:head>

<main class="page pupil-lesson stack" class:large={learn.large} class:focus={learn.focus}>
	{#if view === 'loading'}
		<p class="muted">{t('common.loading')}</p>
	{:else if view === 'missing' || view === 'busy'}
		<section class="card">
			<h1>{t(view === 'busy' ? 'pupilClass.notFoundTitle' : 'pupilClass.lessonMissingTitle')}</h1>
			<p>{t(view === 'busy' ? 'pupilClass.tooMany' : 'pupilClass.lessonMissing')}</p>
		</section>
		{#if code}<a href={to(`/klasa/${code}`)}>{t('pupilClass.backToClass')}</a>{/if}
	{:else if view === 'error'}
		<div class="notice error">{error}</div>
	{:else if lesson && code}
		{#if learn.focus}
			<div class="focus-bar">
				<span class="muted">{t('pupilClass.partOf', { n: at + 1, all: tabs.length })}</span>
				<button
					type="button"
					class="btn secondary"
					onclick={() => {
						learn.focus = false;
						saveLearn();
					}}>{t('pupilClass.focusOff')}</button
				>
			</div>
		{:else}
			<a class="back" href={to(`/klasa/${code}`)}>← {t('pupilClass.backToClass')}</a>
		{/if}
		{#if preview}<div class="notice warn">{t('pupilClass.preview')}</div>{/if}
		<!-- Phase 23 Stage 3 (A1): signing in is optional; in focus mode nothing is around the part. -->
		{#if lesson.adapts && !preview}
			<div class="pupil" hidden={learn.focus}><LessonPupil {code} /></div>
			<LessonActivity {code} lesson={id} part={active} />
		{/if}
		<article class="pp">
			<header class="pp-head">
				<p class="pp-kicker">{t('pupilPage.kicker')}{lesson.date ? ` · ${fmtDate(lesson.date)}` : ''}</p>
				<h1>{lesson.topic}</h1>
			</header>
			{#if lesson.own}
				<p class="pp-muted plain-note">{t('versions.ownLesson')}</p>
			{:else if learn.plain && !hasAdapted}
				<p class="pp-muted plain-note">{t('pupilClass.noPlain')}</p>
			{/if}
			{#if !learn.focus && tabs.length > 1}
				<div class="tabs" role="tablist" aria-label={t('pupilClass.tabsLabel')} tabindex="-1" onkeydown={keys}>
					{#each tabs as k (k)}
						<button
							type="button"
							role="tab"
							id="tab-{k}"
							aria-selected={k === active}
							aria-controls="lesson-part"
							tabindex={k === active ? 0 : -1}
							onclick={() => (chosen = k)}>{tabName(k)}</button
						>
					{/each}
				</div>
			{/if}
			<div class="pp-part" id="lesson-part" role="tabpanel" tabindex="-1" aria-labelledby={learn.focus ? undefined : `tab-${active}`}>
				<h2>{tabName(active)}</h2>
				{#if active === CHECK_TAB && review}
					<SelfCheck
						checklist={review.checklist ?? []}
						check={review.check ?? null}
						shared={!preview && !!pupil.me?.adapts}
						onanswer={(answered) => !preview && reportActivity(code, id, { answered })}
						ontick={(n, all) => !preview && reportActivity(code, id, { ticked: [n, all] })}
					/>
				{:else if part}
					<PupilMaterial material={part} online stepByStep={learn.steps} />
				{/if}
			</div>
			{#if tabs.length > 1}
				<nav class="steps" aria-label={t('pupilClass.tabsLabel')}>
					{#if at > 0}
						<button type="button" class="btn secondary" onclick={() => go(tabs[at - 1])}>← {t('pupilClass.prev')}: {tabName(tabs[at - 1])}</button>
					{/if}
					{#if at < tabs.length - 1}
						<button type="button" class="btn" onclick={() => go(tabs[at + 1])}>{t('pupilClass.next')}: {tabName(tabs[at + 1])} →</button>
					{/if}
				</nav>
			{/if}
			<footer class="pp-foot"><p>{t('pupilPage.aiNotice')}</p></footer>
		</article>
		{#if !learn.focus}<LearnChoice />{/if}
	{/if}
</main>

<style>
	.pupil-lesson { max-width: 50rem; }
	.pupil-lesson :global(.pp) { padding: 0; max-width: none; }
	.back { justify-self: start; }
	.plain-note { margin-top: 0.75rem; }
	.tabs { display: flex; gap: 0.4rem; flex-wrap: wrap; margin-top: 1rem; }
	.tabs button {
		border: 1px solid var(--border);
		background: var(--surface);
		color: var(--text);
		border-radius: 999px;
		padding: 0.4rem 0.9rem;
		font: inherit;
		font-size: 0.95rem;
		cursor: pointer;
	}
	.tabs button[aria-selected='true'] { background: var(--accent); border-color: var(--accent); color: var(--accent-text); font-weight: 600; }
	.pupil-lesson :global(.pp-part) { scroll-margin-top: 1rem; }
	.steps { display: flex; justify-content: space-between; gap: 0.6rem; flex-wrap: wrap; margin-top: 1.5rem; }
	.steps .btn:only-child { margin-left: auto; }
	.focus-bar { display: flex; justify-content: space-between; align-items: center; gap: 0.6rem; flex-wrap: wrap; }
	/* "Większy tekst". */
	.large :global(.pp) { font-size: 20px; line-height: 1.7; }
	.large .tabs button { font-size: 1.05rem; padding: 0.5rem 1rem; }
	/* "Tryb skupienia": one part, a narrower column, nothing around it. */
	.focus { max-width: 40rem; }
	.focus :global(.pp-head) { border-bottom-width: 1px; }
	.focus :global(.pp-foot) { display: none; }
</style>
