<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { api } from '#lib/api.ts';
	import { errorText } from '#lib/errors.ts';
	import type { WorkItem } from '#lib/homework.ts';
	import { fmtStamp, t, type TKey } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import { loadPupil, pupil, signOutPupil } from '#lib/pupil-session.svelte.ts';
	import PupilSignIn from './PupilSignIn.svelte';

	/**
	 * Phase 23 Stage 2, step H2 (the user, 2026-12-11: "Register no. + PIN"): "Prace domowe" on the
	 * class's page - the pupil signs in with the register number and the PIN from the teacher's
	 * slip; the session lasts a school day and names a number, never a person. Signed in, the
	 * pupil sees the class's homework (step H4): to do, started, handed in, graded, not handed in.
	 */
	let { code }: { code: string } = $props();

	let items = $state<WorkItem[] | null>(null);
	let busy = $state(false);
	let error = $state('');

	const me = $derived(pupil.me);

	// Signing in or out (here or on a lesson page) loads or clears the pupil's homework.
	$effect(() => {
		const number = me?.number;
		untrack(() => {
			items = null;
			error = '';
			if (number !== undefined) loadItems();
		});
	});

	async function loadItems() {
		try {
			items = await api<WorkItem[]>('GET', `/api/public/class/${code}/homework`);
		} catch (err) {
			items = [];
			error = errorText(err);
		}
	}

	async function signOut() {
		busy = true;
		await signOutPupil(code);
		busy = false;
	}

	onMount(() => {
		loadPupil(code);
	});
</script>

<section class="card homework" aria-labelledby="homework-title">
	<h2 id="homework-title">{t('homework.title')}</h2>
	{#if !pupil.loaded}
		<p class="muted">{t('common.loading')}</p>
	{:else if me}
		<div class="who">
			<strong>{t('homework.signedIn', { n: me.number })}</strong>
			<button type="button" class="btn secondary" disabled={busy} onclick={signOut}>{t('homework.signOut')}</button>
		</div>
		{#if items?.length}
			<ul class="work">
				{#each items as w (w.id)}
					<li>
						<a href={to(`/klasa/${code}/praca/${w.id}`)}>
							<strong>{w.title}</strong>
							<small>
								<span class="state {w.state}">{t(`homework.wstate_${w.state}` as TKey)}</span>
								{` · ${t(`homework.kind_${w.source}` as TKey)}`}{w.closes_at ? ` · ${t('homework.until', { date: fmtStamp(w.closes_at) })}` : ''}{w.minutes
									? ` · ${t('homework.limit', { n: w.minutes })}`
									: ''}{w.mark ? ` · ${t('homework.markLine', { mark: w.mark })}` : ''}
							</small>
						</a>
					</li>
				{/each}
			</ul>
		{:else if items}
			<p class="muted">{t('homework.none')}</p>
		{/if}
		{#if error}<p class="err" role="alert">{error}</p>{/if}
	{:else}
		<p class="muted">{t('homework.signInLead')}</p>
		<PupilSignIn {code} />
	{/if}
</section>

<style>
	.homework { display: grid; gap: 0.6rem; }
	.homework h2, .homework p { margin: 0; }
	.who { display: flex; gap: 0.75rem; align-items: center; justify-content: space-between; flex-wrap: wrap; }
	.err { color: var(--danger); }
	.work { list-style: none; padding: 0; margin: 0; display: grid; gap: 0.5rem; }
	.work a { display: grid; gap: 0.2rem; padding: 0.7rem 0.9rem; border: 1px solid var(--border); border-radius: var(--radius); color: inherit; text-decoration: none; }
	.work a:hover, .work a:focus-visible { border-color: var(--accent); background: var(--accent-soft); }
	.work strong { overflow-wrap: anywhere; }
	.work small { color: var(--muted); }
	.state { font-weight: 600; }
	.state.todo, .state.started { color: var(--accent); }
	.state.missed { color: var(--danger); }
</style>
