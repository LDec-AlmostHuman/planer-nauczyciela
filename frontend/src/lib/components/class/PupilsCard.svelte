<script lang="ts">
	import { onMount } from 'svelte';
	import { base } from '#lib/paths.ts';
	import { api } from '#lib/api.ts';
	import { apiHref } from '#lib/demo.ts';
	import { errorText } from '#lib/errors.ts';
	import { pupilBase } from '#lib/features.svelte.ts';
	import { fmtStamp, t } from '#lib/i18n/translations.ts';
	import { classLink, opensOnlyHere } from '#lib/pupil-class.ts';
	import type { PupilsView } from '#lib/pupil-class-types.ts';
	import LocalLinkNotice from './LocalLinkNotice.svelte';
	import PupilsCodeSettings from './PupilsCodeSettings.svelte';
	import SharedLessons from './SharedLessons.svelte';

	/**
	 * Phase 23 Stage 1 (the pilot teacher's prototype: the class code, "Sala lekcyjna", "W module ucznia"): the
	 * class page's card "Uczniowie: kod klasy" - the code pupils type or scan (the link and its QR
	 * code; on the kit the laptop's address in the class's network), made, renewed, switched off,
	 * with an optional expiry and the meeting link; and the lessons shared with the class. Changes
	 * are the class's own teacher's; a school admin sees the card. Behind `pupil_module`.
	 */
	let { classId, owner }: { classId: string; owner: boolean } = $props();

	let data = $state<PupilsView | null>(null);
	let busy = $state(false);
	let error = $state('');
	let copied = $state(false);
	let linkInput = $state<HTMLInputElement | null>(null);

	const code = $derived(data?.code ?? null);
	const link = $derived(code ? classLink(pupilBase.url, `${location.origin}${base}`, code.code) : '');
	/** Phase 27: no QR code for a link no phone can open. */
	const here = $derived(opensOnlyHere(pupilBase.url, location.hostname));
	const status = $derived<'' | 'open' | 'off' | 'expired'>(!code ? '' : code.open ? 'open' : code.active ? 'expired' : 'off');

	async function call(method: string, path: string, body?: unknown): Promise<boolean> {
		busy = true;
		error = '';
		try {
			data = await api<PupilsView>(method, `/api/classes/${classId}/pupils${path}`, body);
			return true;
		} catch (e) {
			error = errorText(e);
			return false;
		} finally {
			busy = false;
		}
	}

	async function share(designId: string, method: 'POST' | 'DELETE', versions = false) {
		busy = true;
		error = '';
		try {
			await api(method, `/api/studio/designs/${designId}/share`, method === 'POST' ? { versions } : undefined);
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
		await call('GET', '');
	}

	function renew() {
		if (code && !confirm(t('pupils.renewConfirm'))) return;
		call('POST', '/code');
	}

	function toggle() {
		if (!code) return;
		call('PUT', '/code', { active: !code.active, expires_at: code.expires_at, meeting_url: code.meeting_url ?? '' });
	}

	/** Copy the link; where the browser does not allow it (http on the kit), select it to copy. */
	async function copy() {
		try {
			await navigator.clipboard.writeText(link);
			copied = true;
			setTimeout(() => (copied = false), 2000);
		} catch {
			linkInput?.select();
		}
	}

	onMount(() => {
		call('GET', '');
	});
</script>

<section class="card pupils" aria-labelledby="pupils-title">
	<h2 id="pupils-title">{t('pupils.cardTitle')}</h2>
	<p class="muted">{t('pupils.cardLead')}</p>
	{#if error}<p class="notice error" role="alert">{error}</p>{/if}
	{#if data && !code}
		<p>{t('pupils.noCode')}</p>
		{#if owner}<div><button type="button" class="btn" disabled={busy} onclick={renew}>{t('pupils.makeCode')}</button></div>{/if}
	{:else if code}
		<div class="code-row">
			<div class="code-box">
				<span class="muted">{t('pupils.codeLabel')}</span>
				<strong class="code" class:off={!code.open}>{code.code}</strong>
				{#if status}<span class="state {status}">{t(`pupils.state_${status}`)}</span>{/if}
				{#if code.expires_at}<small class="muted">{t('pupils.expiresAt', { date: fmtStamp(code.expires_at) })}</small>{/if}
			</div>
			{#if code.open && !here}
				<img class="qr" src={apiHref(`/api/classes/${classId}/pupils/qr.svg?link=${encodeURIComponent(link)}`)} alt={t('pupils.qrAlt')} width="160" height="160" />
			{/if}
		</div>
		{#if code.open}
			<LocalLinkNotice />
			<label class="link">
				<span>{t('pupils.link')}</span>
				<span class="row">
					<input bind:this={linkInput} readonly value={link} onfocus={(e) => e.currentTarget.select()} />
					<button type="button" class="btn secondary" onclick={copy}>{copied ? t('pupils.copied') : t('pupils.copy')}</button>
				</span>
				{#if pupilBase.url}<small class="muted">{t('pupils.kitHint')}</small>{/if}
			</label>
		{/if}
		{#if owner}
			<div class="actions">
				<button type="button" class="btn secondary" disabled={busy} onclick={toggle}>
					{code.active ? t('pupils.switchOff') : t('pupils.switchOn')}
				</button>
				<button type="button" class="btn secondary" disabled={busy} onclick={renew}>{t('pupils.renew')}</button>
			</div>
			<PupilsCodeSettings {code} {busy} onsave={(body) => call('PUT', '/code', body)} />
		{/if}
	{/if}
	{#if data}
		<SharedLessons lessons={data.lessons} code={code?.open ? code.code : null} {owner} {busy} onshare={share} />
	{/if}
</section>

<style>
	.pupils { display: grid; gap: 0.75rem; }
	.pupils h2, .pupils p { margin: 0; }
	.code-row { display: flex; gap: 1rem; align-items: center; justify-content: space-between; flex-wrap: wrap; }
	.code-box { display: grid; gap: 0.2rem; }
	.code { font-size: 2rem; letter-spacing: 0.12em; font-variant-numeric: tabular-nums; }
	.code.off { color: var(--muted); text-decoration: line-through; }
	.state { justify-self: start; font-size: 0.85rem; font-weight: 600; padding: 0.1rem 0.6rem; border-radius: 999px; border: 1px solid var(--border); }
	.state.open { background: var(--accent-soft); border-color: var(--accent); color: var(--accent); }
	.state.off, .state.expired { background: var(--warn-bg); border-color: var(--warn-border); }
	.qr { background: #fff; padding: 0.25rem; border-radius: 6px; border: 1px solid var(--border); }
	.link { display: grid; gap: 0.3rem; }
	.link > span:first-child { font-weight: 600; }
	.row { display: flex; gap: 0.5rem; flex-wrap: wrap; }
	.row input { flex: 1 1 16rem; min-width: 0; }
	.actions { display: flex; gap: 0.5rem; flex-wrap: wrap; }
</style>
