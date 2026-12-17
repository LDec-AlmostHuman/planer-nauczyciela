<script lang="ts">
	import { untrack } from 'svelte';
	import { copyText } from '#lib/copy.ts';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { CHATS } from '#lib/studio-chat.ts';
	import { inState, type VersionsView } from '#lib/versions.ts';
	import { pasteVersions, versionsPrompt } from '#lib/versions-api.ts';

	/**
	 * Phase 23 Stage 3, step A3, with the teacher's own ChatGPT or Claude chat: one prompt for every
	 * waiting version (or one pupil's), fetched as the panel shows so that "Kopiuj polecenie" copies
	 * at once, and the chat's answer pasted back. What was missing or refused goes on waiting.
	 */
	let { base, view, onlist }: { base: string; view: VersionsView; onlist: (v: VersionsView) => void } = $props();

	const waiting = $derived(inState(view.pupils, 'paste'));
	/** What waits and what it has so far: a new prompt when it changes. */
	const key = $derived(waiting.map((p) => `${p.version?.id}:${p.version?.updated_at}`).join(','));
	let target = $state<number | ''>('');
	let prompt = $state('');
	let copied = $state<'' | 'ok' | 'failed'>('');
	let text = $state('');
	let working = $state(false);
	let error = $state('');
	let done = $state('');

	$effect(() => {
		const number = target;
		if (key) untrack(() => ask(number));
	});

	async function ask(picked: number | '') {
		// The pupil picked before has their version now: all of them again.
		const number = waiting.some((p) => p.number === picked) ? Number(picked) : undefined;
		prompt = '';
		copied = '';
		try {
			prompt = (await versionsPrompt(base, number)).text ?? '';
		} catch (e) {
			error = errorText(e);
		}
	}

	async function copy() {
		copied = (await copyText(prompt)) ? 'ok' : 'failed';
	}

	async function load(e: SubmitEvent) {
		e.preventDefault();
		working = true;
		error = '';
		done = '';
		try {
			const r = await pasteVersions(base, text, target === '' ? undefined : target);
			done = t('versions.chatDone', { done: r.done, waiting: r.waiting });
			text = '';
			target = '';
			onlist(r.list);
		} catch (err) {
			error = errorText(err);
		} finally {
			working = false;
		}
	}
</script>

{#if waiting.length || done}
	<section class="card chat" aria-labelledby="versions-chat">
		<h2 id="versions-chat">{t('versions.chatTitle')}</h2>
		{#if waiting.length}
			<p class="muted">{t('versions.chatLead')}</p>
			{#if waiting.length > 1}
				<div class="field">
					<label for="versions-for">{t('versions.chatFor')}</label>
					<select id="versions-for" bind:value={target} disabled={working}>
						<option value="">{t('versions.chatForAll', { n: waiting.length })}</option>
						{#each waiting as p (p.number)}<option value={p.number}>{t('homework.numberLabel', { n: p.number })}</option>{/each}
					</select>
				</div>
			{/if}
			<div class="row">
				<button type="button" class="btn" disabled={!prompt} onclick={copy}>{t('versions.chatCopy')}</button>
				{#each CHATS as c (c.id)}
					<a class="btn secondary" href={c.url} target="_blank" rel="noopener noreferrer">{t('studio.chatOpen', { name: c.name })}</a>
				{/each}
			</div>
			{#if copied === 'ok'}<small class="ok" role="status">{t('versions.chatCopied')}</small>{/if}
			{#if copied === 'failed'}
				<small role="status">{t('versions.chatManual')}</small>
				<textarea class="prompt" readonly rows="6" value={prompt} onfocus={(e) => e.currentTarget.select()}></textarea>
			{/if}
			<form onsubmit={load}>
				<label class="field">
					<span>{t('versions.chatAnswer')}</span>
					<textarea rows="5" bind:value={text}></textarea>
				</label>
				<button type="submit" class="btn" disabled={working || !text.trim()}>{t('versions.chatLoad')}</button>
			</form>
		{/if}
		{#if done}<p class="notice ok" role="status">{done}</p>{/if}
		{#if error}<p class="notice error" role="alert">{error}</p>{/if}
	</section>
{/if}

<style>
	.chat { display: grid; gap: 0.6rem; }
	.chat h2, .chat p { margin: 0; }
	.chat .field { margin-bottom: 0.5rem; max-width: 28rem; }
	.chat form .field { max-width: none; }
	.row { display: flex; gap: 0.5rem; flex-wrap: wrap; align-items: center; }
	.ok { color: var(--accent); }
	.prompt { width: 100%; font-family: ui-monospace, monospace; font-size: 0.8rem; }
</style>
