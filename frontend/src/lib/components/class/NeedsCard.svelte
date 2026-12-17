<script lang="ts">
	import { onMount } from 'svelte';
	import { NEEDS, NOTE_MAX, type PupilProfile } from '#lib/adaptation.ts';
	import { api } from '#lib/api.ts';
	import { errorText } from '#lib/errors.ts';
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import { PREF_KEYS, type LearnPrefs } from '#lib/pupil-class.ts';

	/**
	 * Phase 23 Stage 3, step A1 (the pilot teacher's idea; the user, 2026-12-12: the teacher ticks the zalecenia
	 * per register number): "Potrzeby uczniów" - what helps each pupil learn and a short note. What
	 * to do, not the orzeczenie or a diagnosis, and no names. The pupil's own "Jak chcesz się
	 * uczyć?" shows beside it. The class's own teacher only; behind `adaptation`.
	 */
	let { classId }: { classId: string } = $props();

	let all = $state<PupilProfile[] | null>(null);
	let picked = $state<number | null>(null);
	let needs = $state<string[]>([]);
	let note = $state('');
	let busy = $state(false);
	let error = $state('');

	const set = $derived((all ?? []).filter((p) => p.needs.length || p.note || chosen(p.choices).length));
	const url = $derived(`/api/classes/${classId}/profiles`);
	// Step A4: what the pupil did and how they learn, on a page of its own.
	const report = (number: number) => to(`/classes/${classId}/uczen/${number}`);

	function chosen(c: LearnPrefs | null): string[] {
		return PREF_KEYS.filter((k) => c?.[k]).map((k) => t(`pupilClass.pref_${k}` as TKey));
	}

	function pick(p: PupilProfile) {
		picked = picked === p.number ? null : p.number;
		needs = [...p.needs];
		note = p.note;
		error = '';
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		if (picked === null) return;
		busy = true;
		error = '';
		try {
			all = await api<PupilProfile[]>('PUT', `${url}/${picked}`, { needs, note });
			picked = null;
		} catch (err) {
			error = errorText(err);
		} finally {
			busy = false;
		}
	}

	onMount(async () => {
		try {
			all = await api<PupilProfile[]>('GET', url);
		} catch (err) {
			error = errorText(err);
		}
	});
</script>

<section class="card needs" aria-labelledby="needs-title">
	<h2 id="needs-title">{t('adaptation.needsTitle')}</h2>
	<p class="muted">{t('adaptation.needsLead')}</p>
	{#if all && !all.length}
		<p class="notice warn">{t('homework.noSeats')}</p>
	{:else if all}
		<div class="numbers" role="group" aria-label={t('adaptation.pickNumber')}>
			{#each all as p (p.number)}
				<button type="button" class:has={p.needs.length > 0 || !!p.note} aria-pressed={picked === p.number} onclick={() => pick(p)}>{p.number}</button>
			{/each}
		</div>
		{#if picked !== null}
			<form class="edit" onsubmit={save}>
				<h3>{t('homework.numberLabel', { n: picked })} <a href={report(picked)}>{t('adaptation.openReport')}</a></h3>
				<div class="ticks">
					{#each NEEDS as n (n)}
						<label class="tick">
							<input type="checkbox" value={n} bind:group={needs} />
							<span>
								<strong>{t(`adaptation.need_${n}` as TKey)}</strong>
								<small class="muted">{t(`adaptation.need_${n}Hint` as TKey)}</small>
							</span>
						</label>
					{/each}
				</div>
				<div class="field">
					<label for="needs-note">{t('adaptation.note')}</label>
					<input id="needs-note" maxlength={NOTE_MAX} bind:value={note} placeholder={t('adaptation.notePlaceholder')} />
					<small class="muted">{t('adaptation.noteHint')}</small>
				</div>
				<div class="actions">
					<button type="submit" class="btn" disabled={busy}>{t('common.save')}</button>
					<button type="button" class="btn secondary" disabled={busy} onclick={() => (picked = null)}>{t('common.cancel')}</button>
				</div>
			</form>
		{/if}
		{#if set.length}
			<ul class="set">
				{#each set as p (p.number)}
					<li>
						<a href={report(p.number)} title={t('adaptation.openReport')}>{t('homework.numberLabel', { n: p.number })}</a>
						<span>
							{[...p.needs.map((n) => t(`adaptation.need_${n}` as TKey)), p.note].filter(Boolean).join(' · ')}
							{#if chosen(p.choices).length}
								<small class="muted">{t('adaptation.pupilChose', { list: chosen(p.choices).join(', ') })}</small>
							{/if}
						</span>
					</li>
				{/each}
			</ul>
		{:else}
			<p class="muted">{t('adaptation.needsEmpty')}</p>
		{/if}
	{/if}
	{#if error}<p class="notice error" role="alert">{error}</p>{/if}
</section>

<style>
	.needs { display: grid; gap: 0.75rem; }
	.needs h2, .needs h3, .needs p { margin: 0; }
	.numbers { display: flex; gap: 0.35rem; flex-wrap: wrap; }
	.numbers button { min-width: 2.6rem; padding: 0.35rem 0.4rem; font: inherit; font-variant-numeric: tabular-nums; color: var(--text); background: var(--surface); border: 1px solid var(--border); border-radius: 8px; cursor: pointer; }
	.numbers button.has { border-color: var(--accent); background: var(--accent-soft); font-weight: 600; }
	.numbers button[aria-pressed='true'] { background: var(--accent); border-color: var(--accent); color: var(--accent-text); }
	.edit { display: grid; gap: 0.7rem; padding: 0.9rem; border: 1px solid var(--border); border-radius: var(--radius); }
	.edit h3 { display: flex; justify-content: space-between; gap: 0.5rem; flex-wrap: wrap; }
	.edit h3 a { font-size: 0.9rem; font-weight: 400; }
	.ticks { display: grid; gap: 0.5rem; grid-template-columns: repeat(auto-fit, minmax(15rem, 1fr)); }
	.tick { display: flex; gap: 0.6rem; align-items: flex-start; cursor: pointer; }
	.tick input { margin-top: 0.25rem; flex: none; }
	.tick span { display: grid; gap: 0.1rem; }
	.edit .field { margin: 0; }
	.actions { display: flex; gap: 0.5rem; flex-wrap: wrap; }
	.set { list-style: none; margin: 0; padding: 0; display: grid; gap: 0.4rem; }
	.set li { display: grid; grid-template-columns: 4rem 1fr; gap: 0.5rem; }
	.set li > a { font-weight: 600; }
	.set li > span { display: grid; gap: 0.1rem; overflow-wrap: anywhere; }
</style>
