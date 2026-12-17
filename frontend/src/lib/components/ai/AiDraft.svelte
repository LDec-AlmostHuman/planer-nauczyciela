<script lang="ts" generics="D">
	import { onMount } from 'svelte';
	import { api } from '#lib/api.ts';
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import LiveProgress from '#lib/components/LiveProgress.svelte';
	import { copyText } from '#lib/copy.ts';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { CHATS } from '#lib/studio-chat.ts';
	import { newId } from '#lib/uuid.ts';

	/**
	 * Phase 23 Stage 2, step H5 (the user's decision 2026-12-11: "AI drafts, teacher decides"): the
	 * assistant's draft of one work's grade. With a model, "Zaproponuj ocenę (AI)" (a paid key asks
	 * for its tick first, as everywhere); with the teacher's own chat, the prompt is fetched as the
	 * panel shows, so "Kopiuj polecenie" copies at once, and the chat's answer is pasted back. The
	 * draft only fills the form; the teacher saves and returns.
	 *
	 * Step A4 (2026-12-12): shared with the pupil's report - what is asked for and what comes back
	 * (`D`) is the page's; the words come in `labels`.
	 */
	let {
		url,
		chat,
		again,
		disabled,
		labels,
		ondraft
	}: {
		url: string;
		chat: boolean;
		again: boolean;
		disabled: boolean;
		labels: { make: string; again: string; working: string; load: string; privacy: string };
		ondraft: (d: D) => void;
	} = $props();

	const cost = new CostGate();
	let working = $state(false);
	let progressId = $state('');
	let error = $state('');
	let prompt = $state('');
	let copied = $state<'' | 'ok' | 'failed'>('');
	let text = $state('');

	onMount(async () => {
		if (!chat) return;
		try {
			prompt = (await api<{ text: string }>('GET', `${url}/prompt`)).text;
		} catch (e) {
			error = errorText(e);
		}
	});

	async function draft(): Promise<boolean> {
		working = true;
		error = '';
		progressId = newId();
		try {
			ondraft(await api<D>('POST', `${url}/draft`, { progress_id: progressId }));
			return true;
		} catch (e) {
			error = errorText(e);
			return false;
		} finally {
			working = false;
		}
	}

	async function copy() {
		copied = (await copyText(prompt)) ? 'ok' : 'failed';
	}

	async function load() {
		working = true;
		error = '';
		try {
			ondraft(await api<D>('POST', `${url}/paste`, { text }));
			text = '';
		} catch (e) {
			error = errorText(e);
		} finally {
			working = false;
		}
	}
</script>

<section class="assist" aria-label={labels.make}>
	{#if chat}
		<p>{t('homework.chatLead')}</p>
		<div class="row">
			<button type="button" class="btn secondary" disabled={!prompt || disabled} onclick={copy}>{t('homework.chatCopy')}</button>
			{#each CHATS as c (c.id)}
				<a class="btn secondary" href={c.url} target="_blank" rel="noopener noreferrer">{t('studio.chatOpen', { name: c.name })}</a>
			{/each}
		</div>
		{#if copied === 'ok'}<small class="ok" role="status">{t('homework.chatCopied')}</small>{/if}
		{#if copied === 'failed'}
			<small role="status">{t('homework.chatCopyFailed')}</small>
			<textarea class="prompt" readonly rows="6" value={prompt}></textarea>
		{/if}
		<label class="field">
			<span>{t('homework.chatAnswer')}</span>
			<textarea rows="4" bind:value={text}></textarea>
		</label>
		<div><button type="button" class="btn secondary" disabled={working || disabled || !text.trim()} onclick={load}>{labels.load}</button></div>
	{:else}
		<CostConfirm gate={cost} disabled={working || disabled} />
		<div class="row">
			<button type="button" class="btn secondary" disabled={working || disabled || !cost.ok} onclick={() => cost.go(draft)}>
				{again ? labels.again : labels.make}
			</button>
			{#if working}<span class="muted">{labels.working}</span>{/if}
		</div>
		{#if working && progressId}<LiveProgress id={progressId} />{/if}
	{/if}
	<small class="muted">{labels.privacy}</small>
	{#if error}<p class="notice error" role="alert">{error}</p>{/if}
</section>

<style>
	.assist { display: grid; gap: 0.5rem; padding: 0.8rem 0.9rem; border: 1px dashed var(--border); border-radius: var(--radius); }
	.assist p { margin: 0; }
	.assist .field { margin-bottom: 0; }
	.row { display: flex; gap: 0.5rem; flex-wrap: wrap; align-items: center; }
	.ok { color: var(--accent); }
	.prompt { width: 100%; font-family: ui-monospace, monospace; font-size: 0.8rem; }
</style>
