<script lang="ts">
	// 2026-11-10 (user: "show that it is working / doing something as progress, not a pizza
	// spinning, and the estimated time"): the running task as the model writes it - reading or
	// writing, the lesson being written, speed and the time left (also for the lessons queued after it).
	import { api } from '#lib/api.ts';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { currentLocale, t } from '#lib/i18n/translations.ts';
	import { etaWithQueue, share, split, type LiveSnapshot } from '#lib/live-progress.ts';

	/** `id`: the running job (or suggestion) id; `queued`: lessons waiting after this task. */
	let { id, queued = 0 }: { id: string; queued?: number } = $props();

	let snap = $state<LiveSnapshot | null>(null);

	$effect(() => {
		if (STATIC_DEMO || !id) return;
		const current = id;
		let stop = false;
		const poll = async () => {
			try {
				const s = await api<LiveSnapshot | null>('GET', `/api/progress/${current}`);
				if (!stop) snap = s;
			} catch {
				// A missed poll only delays the next figure.
			}
		};
		poll();
		const timer = setInterval(poll, 3000);
		return () => {
			stop = true;
			clearInterval(timer);
		};
	});

	function duration(secs: number): string {
		const { h, m, s } = split(secs);
		if (h > 0) return t('live.hm', { h, m });
		if (m >= 10) return t('live.m', { m });
		if (m > 0) return t('live.ms', { m, s });
		return t('live.s', { s });
	}

	function left(secs: number): string {
		return secs < 60 ? t('live.underMin') : duration(secs);
	}

	const num = (n: number, digits = 0) =>
		new Intl.NumberFormat(currentLocale() === 'pl' ? 'pl-PL' : 'en-GB', { maximumFractionDigits: digits }).format(n);
	const all = $derived(etaWithQueue(snap, queued));
</script>

{#if snap}
	<div class="live" role="status" aria-live="polite">
		{#if snap.label === 'requirements_unit'}
			<p>{t('live.mappingUnit', { i: snap.step_current ?? 1, n: snap.step_total ?? 1 })}</p>
		{:else if snap.label === 'requirements' && (snap.step_total ?? 0) > 0}
			<p>{t('live.mappingItem', { i: snap.step_current ?? 1, n: snap.step_total ?? 1 })}</p>
		{:else if snap.label === 'requirements'}
			<p>{t('live.mapping', { elapsed: duration(snap.phase_secs) })}</p>
		{:else if snap.phase === 'reading'}
			<p>{t('live.reading', { elapsed: duration(snap.phase_secs) })}</p>
			{#if snap.tokens === 0}<p class="muted">{t('live.readingHint')}</p>{/if}
		{:else if snap.items_total > 0 && snap.item_current > 0}
			<p>{t('live.writingItem', { i: snap.item_current, n: snap.items_total })}</p>
		{:else}
			<p>{t('live.writing', { elapsed: duration(snap.elapsed_secs) })}</p>
		{/if}
		<progress max="1" value={share(snap)}></progress>
		{#if snap.eta_secs !== null}
			<p><strong>{t('live.eta', { time: left(snap.eta_secs) })}</strong>
				{#if queued > 0 && all !== null}{t('live.etaAll', { time: left(all) })}{/if}</p>
		{:else}
			<p class="muted">{t('live.etaUnknown')}</p>
		{/if}
		{#if snap.tokens > 0 && snap.tokens_per_sec !== null}
			<p class="muted">{t('live.speed', { tokens: num(snap.tokens), rate: num(snap.tokens_per_sec, 1) })}</p>
		{/if}
	</div>
{/if}

<style>
	.live { display: grid; gap: 0.35rem; }
	.live p { margin: 0; }
	progress { width: 100%; height: 0.5rem; accent-color: var(--accent); }
</style>
