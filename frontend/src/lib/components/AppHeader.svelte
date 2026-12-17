<script lang="ts">
	import { to } from '#lib/paths.ts';
	import { goto } from '$app/navigation';
	import { api } from '#lib/api.ts';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { loadFeatures } from '#lib/features.svelte.ts';
	import { session } from '#lib/session.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';
	import KitStatus from './KitStatus.svelte';
	import { dropDraft } from '#lib/studio-draft.ts';
	import UiLevelSwitch from './UiLevelSwitch.svelte';
	import VersionBadge from './VersionBadge.svelte';

	const isAdmin = $derived(session.me?.user.role === 'school_admin');
	const canStudio = $derived(isAdmin || session.me?.user.role === 'teacher');

	// Phase 12: "Zasady oceniania" is linked only while the grading feature (CR-02) is on.
	$effect(() => {
		if (session.me) loadFeatures();
	});

	async function logout() {
		try {
			await api('POST', '/api/auth/logout');
		} finally {
			session.me = null;
			// Phase 27: what was typed in "Nowa lekcja" stays with its teacher.
			dropDraft(sessionStorage);
			goto(to('/login'));
		}
	}
</script>

<header class="bar">
	<VersionBadge />
	<div class="inner">
		<a class="brand" href={to('/')}>{t('common.appName')}</a>
		{#if session.me}
			<!-- Phase 16 (the pilot teacher): the lesson studio first, the class data ("Dane do uzupełnienia") last. -->
			<nav>
				{#if canStudio}<a href={to('/studio')}>{t('common.studio')}</a>{/if}
				<!-- Phase 20 (the pilot teacher): one entry for the administrator instead of three links. -->
				{#if isAdmin}<a href={to('/admin')}>{t('common.admin')}</a>{/if}
				<a href={to('/klasy')}>{t('common.dashboard')}</a>
				<!-- Phase 21: who writes the lessons (Bielik, Claude or ChatGPT with an own API key). -->
				{#if canStudio}<a href={to('/asystent')}>{t('ai.nav')}</a>{/if}
			</nav>
			<div class="who">
				<!-- Phase 21: simple / standard / advanced view of the studio. -->
				{#if canStudio}<UiLevelSwitch />{/if}
				<span class="muted">{session.me.school_name ?? ''}</span>
				{#if !STATIC_DEMO}<button class="btn secondary" onclick={logout}>{t('common.logout')}</button>{/if}
			</div>
		{/if}
		<!-- Phase 15: laptop kit status lights (hidden on hosted portals and in the static demo). -->
		<div class="kitslot"><KitStatus /></div>
	</div>
</header>

<style>
	.bar { position: relative; background: var(--surface); border-bottom: 1px solid var(--border); }
	.inner { max-width: 960px; margin: 0 auto; padding: 0.7rem 1rem; display: flex; align-items: center; gap: 1.25rem; flex-wrap: wrap; }
	.brand { font-weight: 700; color: var(--text); text-decoration: none; }
	nav { display: flex; flex-wrap: wrap; gap: 0.25rem 1rem; flex: 1; }
	nav a { text-decoration: none; color: var(--muted); white-space: nowrap; }
	nav a:hover { color: var(--text); }
	.who { display: flex; align-items: center; gap: 0.75rem; }
	.kitslot { margin-left: auto; }
	.kitslot:empty { display: none; }
	/* Phones: brand and logout on the first row, navigation below, school name hidden. */
	@media (max-width: 600px) {
		.inner { gap: 0.5rem 1rem; padding: 1.1rem 1rem 0.6rem; }
		.who { margin-left: auto; }
		.who .muted { display: none; }
		nav { order: 3; flex-basis: 100%; flex-wrap: nowrap; gap: 1.1rem; overflow-x: auto; }
	}
</style>
