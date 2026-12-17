<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import { api, ApiError } from '#lib/api.ts';
	import { subjectOf } from '#lib/catalog.ts';
	import ClassCodeForm from '#lib/components/pupil/class/ClassCodeForm.svelte';
	import LearnChoice from '#lib/components/pupil/class/LearnChoice.svelte';
	import PupilHomework from '#lib/components/pupil/class/PupilHomework.svelte';
	import { errorText } from '#lib/errors.ts';
	import { fmtDate, t, type TKey } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import { normalizeCode } from '#lib/pupil-class.ts';
	import type { PublicClass } from '#lib/pupil-class-types.ts';
	import { pupilKinds } from '#lib/pupil-page.ts';

	/**
	 * Phase 23 Stage 1 (the pilot teacher's prototype, the pupils' side): "Witaj w swojej klasie" - the class,
	 * "Sala lekcyjna" when the teacher set a meeting link, "Jak chcesz się uczyć?" and the lessons
	 * shared with the class. No login; nothing about the pupil is sent or kept.
	 */
	type View = 'loading' | 'class' | 'missing' | 'busy' | 'error';

	const code = $derived(normalizeCode(page.params.code ?? ''));
	let data = $state<PublicClass | null>(null);
	let view = $state<View>('loading');
	let error = $state('');

	onMount(async () => {
		if (!code) {
			view = 'missing';
			return;
		}
		try {
			data = await api<PublicClass>('GET', `/api/public/class/${code}`);
			view = 'class';
		} catch (e) {
			if (e instanceof ApiError && e.status === 404) view = 'missing';
			else if (e instanceof ApiError && e.status === 429) view = 'busy';
			else {
				error = errorText(e);
				view = 'error';
			}
		}
	});

	/** The pupils' names of a lesson's parts, in the order of its tabs. */
	const parts = (kinds: string[]) =>
		[...pupilKinds(kinds, false), ...pupilKinds(kinds, true)].map((k) => t(`pupilPage.kind_${k}` as TKey));
</script>

<svelte:head><title>{data ? `${data.name} - ${t('pupilClass.pageTitle')}` : t('pupilClass.pageTitle')}</title></svelte:head>

<main class="page pupil-class stack">
	{#if view === 'loading'}
		<p class="muted">{t('common.loading')}</p>
	{:else if view === 'missing' || view === 'busy'}
		<section class="card">
			<h1>{t('pupilClass.notFoundTitle')}</h1>
			<p>{t(view === 'busy' ? 'pupilClass.tooMany' : 'pupilClass.notFound')}</p>
		</section>
		<ClassCodeForm />
	{:else if view === 'error'}
		<div class="notice error">{error}</div>
	{:else if data && code}
		<header>
			<p class="kicker">{t('pupilClass.welcome')}</p>
			<h1>{data.name} <span class="muted">{subjectOf(data)}</span></h1>
		</header>
		{#if data.meeting_url}
			<section class="card meeting">
				<h2>{t('pupilClass.meetingTitle')}</h2>
				<p class="muted">{t('pupilClass.meetingLead')}</p>
				<div><a class="btn" href={data.meeting_url} target="_blank" rel="noopener noreferrer">{t('pupilClass.meetingJoin')}</a></div>
			</section>
		{/if}
		<!-- Phase 23 Stage 2: homework, the pupil signed in with register number and PIN. -->
		{#if data.homework}<PupilHomework {code} />{/if}
		<LearnChoice />
		<section class="card lessons">
			<h2>{t('pupilClass.lessonsTitle')}</h2>
			{#if data.lessons.length}
				<ul>
					{#each data.lessons as l (l.id)}
						<li>
							<a href={to(`/klasa/${code}/${l.id}`)}>
								<strong>{l.topic}</strong>
								<small class="muted">
									{l.date ? `${t('pupilClass.lessonDate', { date: fmtDate(l.date) })} · ` : ''}{parts(l.kinds).join(', ')}
								</small>
							</a>
						</li>
					{/each}
				</ul>
			{:else}
				<p class="muted">{t('pupilClass.lessonsEmpty')}</p>
			{/if}
		</section>
		<p class="muted small">{t(data.adapts ? 'adaptation.privacy' : data.homework ? 'homework.privacy' : 'pupilClass.privacy')}</p>
	{/if}
</main>

<style>
	.pupil-class { max-width: 40rem; }
	.pupil-class p, .pupil-class h1, .pupil-class h2 { margin: 0; }
	header { display: grid; gap: 0.3rem; }
	.kicker { color: var(--accent); font-weight: 600; font-size: 0.92rem; text-transform: uppercase; letter-spacing: 0.04em; }
	h1 { overflow-wrap: anywhere; }
	.meeting, .lessons { display: grid; gap: 0.6rem; }
	.meeting { border-left: 4px solid var(--accent); }
	ul { list-style: none; padding: 0; margin: 0; display: grid; gap: 0.5rem; }
	li a { display: grid; gap: 0.2rem; padding: 0.75rem 0.9rem; border: 1px solid var(--border); border-radius: var(--radius); color: inherit; text-decoration: none; }
	li a:hover, li a:focus-visible { border-color: var(--accent); background: var(--accent-soft); }
	li strong { overflow-wrap: anywhere; }
	.small { font-size: 0.9rem; }
</style>
