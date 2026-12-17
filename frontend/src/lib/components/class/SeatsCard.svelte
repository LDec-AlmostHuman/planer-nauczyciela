<script lang="ts">
	import { onMount } from 'svelte';
	import { base } from '#lib/paths.ts';
	import { api } from '#lib/api.ts';
	import { errorText } from '#lib/errors.ts';
	import { pupilBase } from '#lib/features.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { classLink } from '#lib/pupil-class.ts';
	import type { PupilsView, SeatsView } from '#lib/pupil-class-types.ts';
	import LocalLinkNotice from './LocalLinkNotice.svelte';
	import PinSlips from './PinSlips.svelte';

	/**
	 * Phase 23 Stage 2, step H2 (the user, 2026-12-11: "Register no. + PIN"): the class's register
	 * numbers and their PINs. "Utwórz numery" makes numbers 1..n with PINs; the PINs are shown once,
	 * on slips to print; "Nowy PIN" replaces a lost one (the old one and its session end). Planer
	 * keeps no names. The class's own teacher only; behind `homework`.
	 */
	let { classId, className, onnumbers }: { classId: string; className: string; onnumbers?: () => void } = $props();

	let seats = $state<SeatsView | null>(null);
	let code = $state<string | null>(null);
	let count = $state<number | null>(null);
	let slips = $state<{ number: number; pin: string }[]>([]);
	let busy = $state(false);
	let error = $state('');

	const numbers = $derived(seats?.numbers ?? []);
	const link = $derived(code ? classLink(pupilBase.url, `${location.origin}${base}`, code) : '');

	async function call(method: string, path: string, body?: unknown) {
		busy = true;
		error = '';
		try {
			const had = seats?.numbers.length;
			seats = await api<SeatsView>(method, `/api/classes/${classId}/seats${path}`, body);
			if (had !== undefined && had !== seats.numbers.length) onnumbers?.();
			if (seats.slips.length) slips = seats.slips;
			count ??= numbers.length ? Math.max(...numbers.map((n) => n.number)) : null;
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}

	function create(e: SubmitEvent) {
		e.preventDefault();
		if (count) call('POST', '', { count });
	}

	function renew(n: number | null) {
		if (!confirm(n === null ? t('homework.renewAllConfirm') : t('homework.renewOneConfirm', { n }))) return;
		call('POST', '/pins', { numbers: n === null ? [] : [n] });
	}

	function remove(n: number) {
		if (confirm(t('homework.deleteConfirm', { n }))) call('DELETE', `/${n}`);
	}

	onMount(async () => {
		await call('GET', '');
		try {
			const p = await api<PupilsView>('GET', `/api/classes/${classId}/pupils`);
			code = p.code?.open ? p.code.code : null;
		} catch {
			code = null;
		}
	});
</script>

<section class="card seats" aria-labelledby="seats-title">
	<h2 id="seats-title">{t('homework.seatsTitle')}</h2>
	<p class="muted">{t('homework.seatsLead')}</p>
	{#if error}<p class="notice error" role="alert">{error}</p>{/if}
	{#if seats && !code}<p class="notice warn">{t('homework.needsCode')}</p>{/if}
	{#if seats}
		<form class="count" onsubmit={create}>
			<label>
				<span>{t('homework.countLabel')}</span>
				<input type="number" min="1" max="60" required bind:value={count} placeholder="28" />
			</label>
			<button type="submit" class="btn" disabled={busy || !count}>{numbers.length ? t('homework.addMore') : t('homework.create')}</button>
		</form>
		{#if numbers.length}
			<small class="muted">{t('homework.addHint')}</small>
			<details>
				<summary>{t('homework.numbersSummary', { n: numbers.length })}</summary>
				<ul class="numbers">
					{#each numbers as s (s.number)}
						<li>
							<span>{t('homework.numberLabel', { n: s.number })}</span>
							<button type="button" class="btn secondary" disabled={busy} onclick={() => renew(s.number)}>{t('homework.renewOne')}</button>
							<button type="button" class="btn secondary" disabled={busy} onclick={() => remove(s.number)}>{t('homework.deleteOne')}</button>
						</li>
					{/each}
				</ul>
				<div><button type="button" class="btn secondary" disabled={busy} onclick={() => renew(null)}>{t('homework.renewAll')}</button></div>
			</details>
		{:else}
			<p class="muted">{t('homework.noNumbers')}</p>
		{/if}
	{/if}
	{#if slips.length}
		<LocalLinkNotice />
		<PinSlips {slips} {className} {code} {link} onhide={() => (slips = [])} />
	{/if}
</section>

<style>
	.seats { display: grid; gap: 0.75rem; }
	.seats h2, .seats p { margin: 0; }
	.count { display: flex; gap: 0.6rem; align-items: end; flex-wrap: wrap; }
	.count label { display: grid; gap: 0.3rem; }
	.count label span { font-weight: 600; }
	/* H7 (2026-12-11): the app's field look (app.css `.field`) - without it the browser's own font and black frame showed. */
	.count input { width: 7rem; font: inherit; color: var(--text); background: var(--surface); border: 1px solid var(--border); border-radius: 8px; padding: 0.45rem 0.6rem; }
	.count input:focus { outline: 2px solid var(--accent); outline-offset: 1px; }
	details { display: grid; gap: 0.5rem; }
	summary { cursor: pointer; font-weight: 600; }
	.numbers { list-style: none; margin: 0.5rem 0; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(17rem, 1fr)); gap: 0.4rem; }
	.numbers li { display: flex; gap: 0.4rem; align-items: center; padding: 0.3rem 0.5rem; border: 1px solid var(--border); border-radius: var(--radius); }
	.numbers li span { flex: 1; font-weight: 600; font-variant-numeric: tabular-nums; }
	.numbers .btn { padding: 0.25rem 0.6rem; font-size: 0.88rem; }
</style>
