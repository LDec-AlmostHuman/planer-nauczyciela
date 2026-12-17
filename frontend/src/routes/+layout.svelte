<script lang="ts">
	import '../app.css';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import AppHeader from '#lib/components/AppHeader.svelte';
	import LicenceBanner from '#lib/components/LicenceBanner.svelte';
	import AiPaused from '#lib/components/ai/AiPaused.svelte';
	import AiKeyNotice from '#lib/components/ai/AiKeyNotice.svelte';
	import PupilDataQuestion from '#lib/components/homework/PupilDataQuestion.svelte';
	import { loadMe, session } from '#lib/session.svelte.ts';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { routePath, to } from '#lib/paths.ts';
	import DemoContact from '#lib/components/DemoContact.svelte';
	import { t } from '#lib/i18n/translations.ts';
	import { onMount } from 'svelte';
	import { observeTypography } from '#lib/typography.ts';

	let { children } = $props();
	let failed = $state(false);

	// Phase 11 (CR-04): the students' page /u/{token} is public - no session, header or guard.
	// Phase 23 Stage 1: so are the pupils' pages of a class code, /klasa and below (not /klasy).
	const publicPage = $derived.by(() => {
		const path = routePath(page.url.pathname);
		return path.startsWith('/u/') || path === '/klasa' || path.startsWith('/klasa/');
	});

	// Phase 14: Polish typography (no-break spaces) on every rendered text, students' page included.
	onMount(() => observeTypography());

	onMount(() => {
		if (publicPage) return;
		loadMe().catch(() => (failed = true));
	});

	// Route guard: login first, then a forced password change.
	$effect(() => {
		if (publicPage || !session.loaded) return;
		const path = routePath(page.url.pathname);
		if (!session.me && path !== '/login') goto(to('/login'));
		else if (session.me?.user.must_change_password && path !== '/password') goto(to('/password'));
	});
</script>

{#if publicPage}
	{@render children()}
{:else}
	<AppHeader />
	<main class="page stack">
		{#if STATIC_DEMO}
			<div class="notice warn" role="status">{t('common.demoBanner')}</div>
		{/if}
		{#if failed}
			<div class="notice error">{t('common.errorGeneric')}</div>
		{:else if !session.loaded}
			<p class="muted">{t('common.loading')}</p>
		{:else}
			{#if session.me?.licence}
				<LicenceBanner licence={session.me.licence} />
			{/if}
			<!-- Phase 21: a kit started for Claude / ChatGPT without an API key yet. -->
			{#if session.me}<AiKeyNotice />{/if}
			<!-- Phase 23 Stage 2 (H6): delete the pupils' data of a past school year? -->
			{#if session.me}<PupilDataQuestion />{/if}
			{@render children()}
			{#if STATIC_DEMO}<DemoContact />{/if}
			<!-- Phase 21: jobs waiting for the AI provider's limit or credit. -->
			{#if session.me}<AiPaused />{/if}
		{/if}
	</main>
{/if}
