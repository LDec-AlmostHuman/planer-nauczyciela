<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import { api, ApiError } from '#lib/api.ts';
	import { subjectOf } from '#lib/catalog.ts';
	import PupilForm from '#lib/components/pupil/PupilForm.svelte';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import type { PublicRound } from '#lib/studio-types.ts';

	/**
	 * Public students' page (Phase 11, CR-04): no login, no app header, anonymous answers.
	 * The root layout lets `/u/...` through without a session. Mobile first (390 px wide phones).
	 * The static demo shows the recorded round with a note; sending is refused there (read-only).
	 */
	type View = 'loading' | 'form' | 'thanks' | 'closed' | 'missing' | 'error';

	const token = $derived(page.params.token ?? '');
	let round = $state<PublicRound | null>(null);
	let view = $state<View>('loading');
	let error = $state('');

	onMount(async () => {
		try {
			round = await api<PublicRound>('GET', `/api/public/round/${encodeURIComponent(token)}`);
			view = round.closed ? 'closed' : 'form';
		} catch (e) {
			if (e instanceof ApiError && (e.code === 'not_found' || e.status === 404)) view = 'missing';
			else {
				error = errorText(e);
				view = 'error';
			}
		}
	});
</script>

<svelte:head><title>{t('pupil.pageTitle')}</title></svelte:head>

<main class="page pupil stack">
	{#if view === 'loading'}
		<p class="muted">{t('common.loading')}</p>
	{:else if view === 'missing'}
		<section class="card">
			<h1>{t('pupil.notFoundTitle')}</h1>
			<p>{t('pupil.notFound')}</p>
		</section>
	{:else if view === 'error'}
		<div class="notice error">{error}</div>
	{:else if view === 'closed'}
		<section class="card">
			<h1>{t('pupil.closedTitle')}</h1>
			<p>{t('pupil.closed')}</p>
		</section>
	{:else if view === 'thanks'}
		<section class="card" role="status">
			<h1>{t('pupil.thanksTitle')}</h1>
			<p>{t('pupil.thanks')}</p>
		</section>
	{:else if round}
		<header>
			<h1>{t('pupil.pageTitle')}</h1>
			<p class="lead">{t('pupil.intro')}</p>
			<p class="topic">
				<span>{t('pupil.topic', { topic: round.topic })}</span>
				{#if round.subject}<span class="badge">{subjectOf(round)}</span>{/if}
			</p>
		</header>
		{#if STATIC_DEMO}<div class="notice warn">{t('pupil.demo')}</div>{/if}
		<PupilForm {round} {token} ondone={(v) => (view = v)} />
	{/if}
</main>

<style>
	.pupil { max-width: 36rem; }
	.pupil p { margin: 0; }
	header { display: grid; gap: 0.4rem; }
	header h1 { margin: 0; }
	.topic { display: flex; gap: 0.4rem 0.75rem; flex-wrap: wrap; align-items: center; font-weight: 600; overflow-wrap: anywhere; }
</style>
