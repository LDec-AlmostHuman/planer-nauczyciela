<script lang="ts">
	// Phase 22 (B5, the pilot teacher's prototype: the rozkład in the teacher's own ChatGPT or Claude chat):
	// the plan's jobs waiting for the chat - the outline first, then the lessons of the działy
	// (2026-12-11: and their unit materials, in a pack of their own).
	// The steps are the studio's (`studio/chat/ChatPanel.svelte`): the prompt is ready as soon as
	// the panel shows, so "Kopiuj polecenie" copies at once; several waiting działy go in one
	// prompt ("Wczytaj działy"), or one at a time; the answer is checked like a model's, and a
	// dział that was missing or refused stays here with the reason.
	import { onMount, untrack } from 'svelte';
	import { getAi } from '#lib/ai.ts';
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { copyText } from '#lib/copy.ts';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { pastedName, planChatPaste, planChatPrompt, planJobName, planWaiting, type PlanChatPrompt } from '#lib/plan-chat.ts';
	import { packable as canPack } from '#lib/plan-chat-kinds.ts';
	import { CHATS } from '#lib/studio-chat.ts';
	import type { Job, Programme } from '#lib/types.ts';

	let {
		programme,
		busy,
		run,
		onpasted
	}: {
		programme: Programme;
		busy: boolean;
		run: (method: string, path: string, body?: unknown) => Promise<boolean>;
		onpasted: () => void;
	} = $props();

	type Note = { kind: 'ok' | 'warn' | 'error'; text: string };

	const units = $derived(programme.outline?.units ?? []);
	const waiting = $derived(planWaiting(programme));
	const dzialy = $derived(waiting.filter((j) => j.stage !== 'outline'));
	/** Several działy of one kind and nothing else wait: one prompt for all of them. */
	const packable = $derived(canPack(waiting));
	/** 2026-12-11: only the działy's unit materials wait (asked for after the lessons). */
	const materialsOnly = $derived(waiting.length > 0 && waiting.every((j) => j.stage === 'materials'));
	/** Phase 25 B6: only the requirements of a plan moved onto the new podstawa wait. */
	const requirementsOnly = $derived(waiting.length > 0 && waiting.every((j) => j.stage === 'requirements'));
	/** The job the prompt and the answer are for; '' = every waiting dział, or the first job. */
	let target = $state('');
	let prompt = $state<PlanChatPrompt | null>(null);
	let preparing = $state(false);
	let showPrompt = $state(false);
	let text = $state('');
	let working = $state(false);
	let note = $state<Note | null>(null);
	let assistantIsChat = $state(false);
	// Phase 22 (B7): back to an assistant on a paid API key - after the tick.
	const cost = new CostGate();

	const pack = $derived(!target && packable);
	const name = (j: Job) => planJobName(j, units);
	const targetJob = $derived(waiting.find((j) => j.id === target) ?? null);
	const outlineWaits = $derived(waiting.some((j) => j.stage === 'outline'));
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
			prompt = await planChatPrompt(programme.id, job || undefined);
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

	async function fix(j: Job) {
		target = j.id;
		const ok = await copyText(t('studio.chatFixText', { reason: j.chat_error ?? '' }));
		note = ok ? { kind: 'ok', text: t('studio.chatFixCopied') } : { kind: 'warn', text: t('studio.chatCopyManual') };
	}

	async function paste(e: SubmitEvent) {
		e.preventDefault();
		working = true;
		note = null;
		try {
			const r = await planChatPaste(programme.id, text, target || undefined);
			const list = (codes: string[]) => codes.map((c) => pastedName(c, units)).join(', ');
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

<section class="chat" aria-labelledby="plan-chat-title">
	<h3 id="plan-chat-title">
		{#if materialsOnly}
			{t(pack ? 'programme.chatTitleMaterialsPack' : 'programme.chatTitleMaterials')}
		{:else if requirementsOnly}
			{t(pack ? 'programme.chatTitleRequirementsPack' : 'programme.chatTitleRequirements')}
		{:else}
			{t(pack ? 'programme.chatTitlePack' : 'programme.chatTitle')}
		{/if}
	</h3>
	<p class="muted">{t('studio.chatLead')}</p>
	{#if outlineWaits}<p class="muted">{t('programme.chatAfterOutline')}</p>{/if}
	<p>{t('studio.chatWaits')}</p>
	<ul>
		{#each waiting as j (j.id)}
			<li>
				<strong>{name(j)}</strong>
				{#if j.chat_error}
					<span class="bad">- {t('studio.chatRefused')}</span>
					<div class="refused">
						<small class="muted">{t('studio.chatReason', { reason: j.chat_error })}</small>
						<button type="button" class="btn secondary" onclick={() => fix(j)}>{t('studio.chatFixCopy')}</button>
					</div>
				{/if}
			</li>
		{/each}
	</ul>

	{#if waiting.length > 1}
		<div class="field for">
			<label for="plan-chat-for">{t('studio.chatFor')}</label>
			<select id="plan-chat-for" bind:value={target} disabled={working}>
				<option value="">{packable ? t('programme.chatForAll', { n: dzialy.length }) : name(waiting[0])}</option>
				{#each packable ? waiting : waiting.slice(1) as j (j.id)}
					<option value={j.id}>{name(j)}</option>
				{/each}
			</select>
		</div>
	{/if}

	<h4>{t('studio.chatStep1')}</h4>
	<div class="row">
		<button type="button" class="btn" disabled={!prompt?.text || preparing} onclick={copy}>
			{preparing ? t('studio.chatPreparing') : t('studio.chatCopy')}
		</button>
	</div>
	<details bind:open={showPrompt}>
		<summary>{t('studio.chatShow')}</summary>
		<textarea readonly rows="8" value={prompt?.text ?? ''} aria-label={t('studio.chatShow')} onfocus={(e) => e.currentTarget.select()}></textarea>
	</details>

	<h4>{t('studio.chatStep2')}</h4>
	<div class="row">
		{#each CHATS as c (c.id)}
			<a class="btn secondary" href={c.url} target="_blank" rel="noopener noreferrer">{t('studio.chatOpen', { name: c.name })}</a>
		{/each}
	</div>
	<p class="muted small">{t('studio.chatPrivacy')}</p>

	<h4>{t('studio.chatStep3')}</h4>
	<form onsubmit={paste}>
		<textarea bind:value={text} rows="6" placeholder={t('studio.chatPastePlaceholder')} aria-label={t('studio.chatStep3')}></textarea>
		{#if targetJob}<p class="muted small">{t('studio.chatPasteTo', { name: name(targetJob) })}</p>{/if}
		<div class="row">
			<button type="submit" class="btn" disabled={working || busy || !text.trim()}>
				{working
					? t('studio.chatLoading')
					: t(
							pack
								? materialsOnly
									? 'programme.chatLoadPackMaterials'
									: requirementsOnly
										? 'programme.chatLoadPackRequirements'
										: 'programme.chatLoadPack'
								: 'studio.chatLoad'
						)}
			</button>
		</div>
		{#if pack}<p class="muted small">{t('programme.chatLoadPackHint')}</p>{/if}
	</form>
	{#if note}
		<p class="notice {note.kind}" role="status">{note.text}</p>
	{/if}

	{#if programme.via_chat && !assistantIsChat}
		<div class="back">
			<CostConfirm gate={cost} disabled={busy || working} />
			<button
				type="button"
				class="btn secondary"
				disabled={busy || working || !cost.ok}
				onclick={() => cost.go(() => run('POST', `/api/programmes/${programme.id}/chat/mode`, { chat: false }))}
			>
				{t('studio.chatBack')}
			</button>
			<small class="muted">{t('programme.chatBackHint')}</small>
		</div>
	{/if}
</section>

<style>
	.chat { display: grid; gap: 0.6rem; }
	.chat h3, .chat h4, .chat p { margin: 0; }
	.chat h3 { font-size: 1.05rem; }
	.chat h4 { font-size: 1rem; margin-top: 0.4rem; }
	ul { margin: 0.25rem 0 0; padding-left: 1.25rem; display: grid; gap: 0.35rem; }
	.bad { color: var(--danger, #b42318); }
	.refused { display: grid; gap: 0.35rem; justify-items: start; margin-top: 0.25rem; }
	.refused small { overflow-wrap: anywhere; }
	.for { max-width: 28rem; }
	.row { display: flex; gap: 0.6rem; flex-wrap: wrap; align-items: center; }
	textarea { width: 100%; box-sizing: border-box; font: inherit; }
	details textarea { margin-top: 0.4rem; font-family: ui-monospace, monospace; font-size: 0.85rem; }
	summary { cursor: pointer; }
	.small { font-size: 0.88rem; }
	.back { display: flex; gap: 0.6rem; flex-wrap: wrap; align-items: center; border-top: 1px solid var(--border); padding-top: 0.6rem; }
</style>
