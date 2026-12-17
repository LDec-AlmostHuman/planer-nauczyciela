<script lang="ts">
	// Phase 21 (2026-12-10, the user): when the provider's limit or credit runs out, a pop-up says
	// the work resumes when it can, resumes it by itself, and offers "Doładuj" (top up at the
	// provider) and "Odśwież" (try now). Jobs wait on the server (`not_before`), so nothing is lost
	// when the page is closed.
	import { onDestroy, onMount } from 'svelte';
	import { BILLING_URL, getAi, pausedJobs, resumeJobs, type Paused, type ProviderId } from '#lib/ai.ts';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { errorText } from '#lib/errors.ts';
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import { session } from '#lib/session.svelte.ts';

	const POLL_MS = 30_000;
	let paused = $state<Paused[]>([]);
	let provider = $state<ProviderId>('local');
	let dismissed = $state('');
	let note = $state('');
	let busy = $state(false);
	let timer: ReturnType<typeof setInterval> | undefined;

	const active = $derived(
		!!session.me?.user.school_id && (session.me.user.role === 'teacher' || session.me.user.role === 'school_admin')
	);
	// The most pressing reason first: no credit, then the spending cap, then a short limit.
	const top = $derived(
		[...paused].sort((a, b) => rank(a.reason) - rank(b.reason))[0] as Paused | undefined
	);
	const total = $derived(paused.reduce((n, p) => n + p.jobs, 0));
	const stateKey = $derived(top ? `${top.reason}:${total}` : '');
	const open = $derived(!!top && stateKey !== dismissed);

	function rank(r: Paused['reason']): number {
		return r === 'quota' ? 0 : r === 'spend_limit' ? 1 : 2;
	}

	function time(iso: string): string {
		const d = new Date(iso);
		if (Number.isNaN(d.getTime())) return '';
		return d.toLocaleTimeString('pl-PL', { hour: '2-digit', minute: '2-digit' });
	}

	async function poll() {
		if (!active || STATIC_DEMO) return;
		try {
			const r = await pausedJobs();
			const had = paused.length > 0;
			paused = r.paused;
			if (r.paused.length && !had) provider = (await getAi()).effective;
			if (!r.paused.length) note = '';
		} catch {
			// A failed check is not worth a message - the next one comes soon.
		}
	}

	async function refresh() {
		busy = true;
		try {
			const r = await resumeJobs();
			note = t('ai.refreshed', { n: r.resumed });
			setTimeout(poll, 5000);
		} catch (e) {
			note = errorText(e);
		} finally {
			busy = false;
		}
	}

	onMount(() => {
		poll();
		timer = setInterval(poll, POLL_MS);
	});
	onDestroy(() => clearInterval(timer));
</script>

{#if open && top}
	<div class="pop card" role="alertdialog" aria-labelledby="ai-paused-title" aria-describedby="ai-paused-text">
		<h2 id="ai-paused-title">{t(`ai.pausedTitle_${top.reason}` as TKey)}</h2>
		<p id="ai-paused-text">{t(`ai.pausedText_${top.reason}` as TKey, { time: time(top.resume_at) })}</p>
		<p class="muted">{t('ai.pausedJobs', { n: total })} · {t('ai.pausedSafe')}</p>
		{#if note}<p class="muted" role="status">{note}</p>{/if}
		<div class="actions">
			{#if BILLING_URL[provider]}
				<a class="btn" href={BILLING_URL[provider]} target="_blank" rel="noopener noreferrer">{t('ai.topUp')}</a>
			{/if}
			<button type="button" class="btn secondary" disabled={busy} onclick={refresh}>{t('ai.refresh')}</button>
			<button type="button" class="btn secondary" onclick={() => (dismissed = stateKey)}>{t('ai.close')}</button>
		</div>
	</div>
{/if}

<style>
	.pop {
		position: fixed; z-index: 50; right: 1rem; bottom: 1rem; max-width: min(28rem, calc(100vw - 2rem));
		box-shadow: 0 8px 30px rgb(0 0 0 / 0.18); border-left: 4px solid var(--warn-border);
	}
	h2 { margin: 0 0 0.4rem; font-size: 1.05rem; }
	p { margin: 0.35rem 0; }
	.actions { display: flex; gap: 0.5rem; flex-wrap: wrap; margin-top: 0.6rem; }
	.actions .btn { text-decoration: none; }
</style>
