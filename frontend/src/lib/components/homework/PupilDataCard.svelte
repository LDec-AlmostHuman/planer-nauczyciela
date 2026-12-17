<script lang="ts">
	import { onMount } from 'svelte';
	import { api } from '#lib/api.ts';
	import { errorText } from '#lib/errors.ts';
	import { fmtDate, t } from '#lib/i18n/translations.ts';

	/**
	 * Phase 23 Stage 2, step H6 (the user, 2026-12-11: "teacher should approve deleting it"): what
	 * the class holds about its pupils - register numbers, homework, pupils' work - when Planer will
	 * ask about deleting it, and "Usuń" at any time. Shown only while there is something to delete.
	 */
	let { classId, className, ondeleted }: { classId: string; className: string; ondeleted: () => void } = $props();

	type Held = { seats: number; homework: number; works: number; ask_from: string | null; due: boolean };
	let held = $state<Held | null>(null);
	let busy = $state(false);
	let error = $state('');
	let note = $state('');
	const url = $derived(`/api/classes/${classId}/pupil-data`);

	onMount(async () => {
		try {
			held = await api<Held>('GET', url);
		} catch {
			held = null;
		}
	});

	async function remove() {
		if (!confirm(t('homework.dataDeleteConfirm', { name: className }))) return;
		busy = true;
		error = '';
		try {
			held = await api<Held>('DELETE', url);
			note = t('homework.dataDeleted', { name: className });
			ondeleted();
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}
</script>

{#if note}
	<p class="notice ok" role="status">{note}</p>
{:else if held && held.seats + held.homework > 0}
	<section class="card pupil-data" aria-labelledby="pupil-data-title">
		<h2 id="pupil-data-title">{t('homework.dataTitle')}</h2>
		<p>{t('homework.dataHeld', { seats: held.seats, homework: held.homework, works: held.works })}</p>
		{#if held.ask_from}<p class="muted">{t('homework.dataWhen', { date: fmtDate(held.ask_from) })}</p>{/if}
		{#if error}<p class="notice error" role="alert">{error}</p>{/if}
		<div><button type="button" class="btn secondary" disabled={busy} onclick={remove}>{t('homework.dataDelete')}</button></div>
	</section>
{/if}

<style>
	.pupil-data { display: grid; gap: 0.5rem; }
	.pupil-data h2, .pupil-data p { margin: 0; }
</style>
