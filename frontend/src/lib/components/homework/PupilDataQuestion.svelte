<script lang="ts">
	import { page } from '$app/state';
	import { api } from '#lib/api.ts';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { errorText } from '#lib/errors.ts';
	import { fmtDate, t } from '#lib/i18n/translations.ts';
	import { routePath } from '#lib/paths.ts';
	import { session } from '#lib/session.svelte.ts';

	/**
	 * Phase 23 Stage 2, step H6 (the user, 2026-12-11: "teacher should approve deleting it, so
	 * automatic, but needs to mention it. Otherwise it stays and when logged in should remind every
	 * 30 days."): on the teacher's pages, per class whose school year ended 60 days ago, "Usunąć?" -
	 * "Usuń" deletes the pupils' numbers, PINs, homework, hand-ins and grades; "Zostaw" asks again in
	 * 30 days. Checked again on every page change, so an answer given on the class page counts here.
	 */
	type Due = { class_id: string; name: string; school_year: string; seats: number; homework: number; works: number };
	let due = $state<Due[]>([]);
	let busy = $state('');
	let error = $state('');
	let note = $state('');
	const here = $derived(routePath(page.url.pathname));

	$effect(() => {
		void here;
		if (STATIC_DEMO || !session.me?.user.school_id) return;
		api<Due[]>('GET', '/api/homework/retention')
			.then((list) => (due = list))
			.catch(() => (due = []));
	});

	async function answer(d: Due, keep: boolean) {
		if (!keep && !confirm(t('homework.dataDeleteConfirm', { name: d.name }))) return;
		busy = d.class_id;
		error = '';
		try {
			const url = `/api/classes/${d.class_id}/pupil-data`;
			const r = await api<{ ask_from: string | null }>(keep ? 'POST' : 'DELETE', keep ? `${url}/keep` : url);
			note = keep ? t('homework.askKept', { date: fmtDate(r.ask_from) }) : t('homework.dataDeleted', { name: d.name });
			due = due.filter((x) => x.class_id !== d.class_id);
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = '';
		}
	}
</script>

{#each due as d (d.class_id)}
	<div class="notice warn ask" role="region" aria-label={t('homework.askTitle', { name: d.name, year: d.school_year })}>
		<strong>{t('homework.askTitle', { name: d.name, year: d.school_year })}</strong>
		<span>{t('homework.askText', { seats: d.seats, homework: d.homework, works: d.works })}</span>
		<div class="actions">
			<button type="button" class="btn" disabled={busy === d.class_id} onclick={() => answer(d, false)}>{t('homework.askDelete')}</button>
			<button type="button" class="btn secondary" disabled={busy === d.class_id} onclick={() => answer(d, true)}>{t('homework.askKeep')}</button>
		</div>
	</div>
{/each}
{#if error}<p class="notice error" role="alert">{error}</p>{/if}
{#if note}<p class="notice ok" role="status">{note}</p>{/if}

<style>
	.ask { display: grid; gap: 0.4rem; }
	.actions { display: flex; gap: 0.5rem; flex-wrap: wrap; }
</style>
