<script lang="ts">
	// Phase 22 (the pilot teacher's prototype: "Kopiuj polecenie → Otwórz ChatGPT → Wklej wynik"):
	// the lesson's jobs that wait for the teacher's own ChatGPT or Claude chat. The prompt is ready
	// as soon as the panel shows, so "Kopiuj polecenie" copies at once (browsers let a page copy only
	// right after a click). Several waiting materials go in one prompt ("Wczytaj pakiet"), or one at
	// a time; the answer is checked like a model's, and what was missing or refused stays here.
	import { onMount, untrack } from 'svelte';
	import { getAi } from '#lib/ai.ts';
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { copyText } from '#lib/copy.ts';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { jobName } from '#lib/studio.ts';
	import { CHATS, chatPaste, chatPrompt, waitingJobs, type ChatPrompt } from '#lib/studio-chat.ts';
	import type { Design, StudioJob } from '#lib/studio-types.ts';
	import ChatWaiting from './ChatWaiting.svelte';

	let {
		design,
		busy,
		run,
		onpasted
	}: {
		design: Design;
		busy: boolean;
		run: (method: string, path: string, body?: unknown) => Promise<boolean>;
		onpasted: () => void;
	} = $props();

	type Note = { kind: 'ok' | 'warn' | 'error'; text: string };

	const waiting = $derived(waitingJobs(design));
	const materials = $derived(waiting.filter((j) => j.stage === 'material'));
	/** Several materials and nothing else wait: one prompt for all of them. */
	const packable = $derived(materials.length > 1 && materials.length === waiting.length);
	/** The job the prompt and the answer are for; '' = all waiting materials, or the first job. */
	let target = $state('');
	let prompt = $state<ChatPrompt | null>(null);
	let preparing = $state(false);
	let showPrompt = $state(false);
	let text = $state('');
	let working = $state(false);
	let note = $state<Note | null>(null);
	let assistantIsChat = $state(false);
	// Phase 22 (B7): back to an assistant on a paid API key - after the tick.
	const cost = new CostGate();

	const pack = $derived(!target && packable);
	const targetJob = $derived(waiting.find((j) => j.id === target) ?? null);
	/** What waits (and why it was refused): a new prompt when it changes. */
	const key = $derived(waiting.map((j) => `${j.id}:${j.chat_error ?? ''}`).join(','));

	onMount(() => {
		getAi()
			.then((s) => (assistantIsChat = s.effective === 'chat'))
			.catch(() => {});
	});

	$effect(() => {
		const job = target;
		if (!key) return;
		untrack(() => load(job));
	});

	async function load(job: string) {
		preparing = true;
		try {
			prompt = await chatPrompt(design.id, job || undefined);
		} catch (e) {
			// The chosen job no longer waits: back to all of them.
			if (job) target = '';
			else note = { kind: 'error', text: errorText(e) };
		} finally {
			preparing = false;
		}
	}

	async function copy() {
		if (!prompt?.text) return;
		const ok = await copyText(prompt.text);
		if (!ok) showPrompt = true;
		note = ok
			? { kind: 'ok', text: t('studio.chatCopied', { n: prompt.text.length }) }
			: { kind: 'warn', text: t('studio.chatCopyManual') };
	}

	async function fix(j: StudioJob) {
		target = j.id;
		const ok = await copyText(t('studio.chatFixText', { reason: j.chat_error ?? '' }));
		note = ok ? { kind: 'ok', text: t('studio.chatFixCopied') } : { kind: 'warn', text: t('studio.chatCopyManual') };
	}

	/** A code the server names (a material kind, or a stage) as the teacher sees it. */
	function nameOf(code: string): string {
		const j = waiting.find((x) => x.kind === code || x.stage === code);
		return j ? jobName(j) : code;
	}

	async function paste(e: SubmitEvent) {
		e.preventDefault();
		working = true;
		note = null;
		try {
			const r = await chatPaste(design.id, text, target || undefined);
			const list = (codes: string[]) => codes.map(nameOf).join(', ');
			const parts = [t('studio.chatTaken', { list: list(r.taken) })];
			if (r.missing.length) parts.push(t('studio.chatMissing', { list: list(r.missing) }));
			note = { kind: r.missing.length ? 'warn' : 'ok', text: parts.join(' ') };
			text = '';
			target = '';
			onpasted();
		} catch (err) {
			note = { kind: 'error', text: errorText(err) };
		} finally {
			working = false;
		}
	}
</script>

<section class="card chat" aria-labelledby="chat-title">
	<h2 id="chat-title">{t(pack ? 'studio.chatTitlePack' : 'studio.chatTitle')}</h2>
	<p class="muted">{t('studio.chatLead')}</p>
	<ChatWaiting {waiting} onfix={fix} />

	{#if waiting.length > 1}
		<div class="field for">
			<label for="chat-for">{t('studio.chatFor')}</label>
			<select id="chat-for" bind:value={target} disabled={working}>
				<option value="">{packable ? t('studio.chatForAll', { n: materials.length }) : jobName(waiting[0])}</option>
				{#each packable ? waiting : waiting.slice(1) as j (j.id)}
					<option value={j.id}>{jobName(j)}</option>
				{/each}
			</select>
		</div>
	{/if}

	<h3>{t('studio.chatStep1')}</h3>
	<div class="row">
		<button type="button" class="btn" disabled={!prompt?.text || preparing} onclick={copy}>
			{preparing ? t('studio.chatPreparing') : t('studio.chatCopy')}
		</button>
	</div>
	<details bind:open={showPrompt}>
		<summary>{t('studio.chatShow')}</summary>
		<textarea readonly rows="8" value={prompt?.text ?? ''} aria-label={t('studio.chatShow')} onfocus={(e) => e.currentTarget.select()}></textarea>
	</details>

	<h3>{t('studio.chatStep2')}</h3>
	<div class="row">
		{#each CHATS as c (c.id)}
			<a class="btn secondary" href={c.url} target="_blank" rel="noopener noreferrer">{t('studio.chatOpen', { name: c.name })}</a>
		{/each}
	</div>
	<p class="muted small">{t('studio.chatPrivacy')}</p>

	<h3>{t('studio.chatStep3')}</h3>
	<form onsubmit={paste}>
		<textarea bind:value={text} rows="6" placeholder={t('studio.chatPastePlaceholder')} aria-label={t('studio.chatStep3')}></textarea>
		{#if targetJob}<p class="muted small">{t('studio.chatPasteTo', { name: jobName(targetJob) })}</p>{/if}
		<div class="row">
			<button type="submit" class="btn" disabled={working || busy || !text.trim()}>
				{working ? t('studio.chatLoading') : t(pack ? 'studio.chatLoadPack' : 'studio.chatLoad')}
			</button>
			{#if pack}<span class="muted small">{t('studio.chatLoadPackHint')}</span>{/if}
		</div>
	</form>
	{#if note}
		<p class="notice {note.kind}" role="status">{note.text}</p>
	{/if}

	{#if design.via_chat && !assistantIsChat}
		<div class="back">
			<CostConfirm gate={cost} disabled={busy || working} />
			<button
				type="button"
				class="btn secondary"
				disabled={busy || working || !cost.ok}
				onclick={() => cost.go(() => run('POST', '/chat/mode', { chat: false }))}
			>
				{t('studio.chatBack')}
			</button>
			<small class="muted">{t('studio.chatBackHint')}</small>
		</div>
	{/if}
</section>

<style>
	.chat { display: grid; gap: 0.6rem; }
	.chat h2, .chat h3, .chat p { margin: 0; }
	.chat h3 { font-size: 1rem; margin-top: 0.4rem; }
	.for { max-width: 28rem; }
	.row { display: flex; gap: 0.6rem; flex-wrap: wrap; align-items: center; }
	textarea { width: 100%; box-sizing: border-box; font: inherit; }
	details textarea { margin-top: 0.4rem; font-family: ui-monospace, monospace; font-size: 0.85rem; }
	summary { cursor: pointer; }
	.small { font-size: 0.88rem; }
	.back { display: flex; gap: 0.6rem; flex-wrap: wrap; align-items: center; border-top: 1px solid var(--border); padding-top: 0.6rem; }
</style>
