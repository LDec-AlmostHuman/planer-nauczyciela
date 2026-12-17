<script lang="ts">
	// Phase 20 (the pilot teacher's test, 2026-11-18): one "Administracja" entry instead of three menu links.
	// the pilot teacher asked what "Klucze API", "Licencja" and "Użytkownicy" are for and who should see them -
	// this page says it in one line each. Only the school administrator gets here; teachers never
	// see this part. "Klucze API" is left out of the offline kit (nothing can connect to it there).
	import { onMount } from 'svelte';
	import { api } from '#lib/api.ts';
	import { features } from '#lib/features.svelte.ts';
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import { session } from '#lib/session.svelte.ts';

	const isAdmin = $derived(session.me?.user.role === 'school_admin');
	let kit = $state(true);

	onMount(async () => {
		try {
			kit = (await api<{ kit: boolean }>('GET', '/api/meta/status')).kit;
		} catch {
			kit = true;
		}
	});

	type Item = { href: string; title: TKey; desc: TKey };
	const items = $derived<Item[]>([
		{ href: '/admin/users', title: 'common.users', desc: 'admin.hubUsers' },
		{ href: '/admin/licence', title: 'common.licence', desc: 'admin.hubLicence' },
		...(features.grading ? [{ href: '/admin/grading', title: 'grading.adminNav', desc: 'admin.hubGrading' } as Item] : []),
		...(kit ? [] : [{ href: '/admin/api-keys', title: 'common.apiKeys', desc: 'admin.hubApiKeys' } as Item])
	]);
</script>

<h1>{t('common.admin')}</h1>
{#if isAdmin}
	<p class="muted">{t('admin.hubLead')}</p>
	<div class="stack">
		{#each items as it (it.href)}
			<section class="card">
				<h2><a href={to(it.href)}>{t(it.title)}</a></h2>
				<p class="muted">{t(it.desc)}</p>
			</section>
		{/each}
	</div>
{:else}
	<p class="muted">{t('admin.hubOnlyAdmin')}</p>
{/if}

<style>
	h2 { margin: 0 0 0.3rem; font-size: 1.1rem; }
	section p { margin: 0; }
</style>
