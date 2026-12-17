<script lang="ts">
	import { api } from '#lib/api.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { asLines } from '#lib/plan-topics.ts';
	import RozkladCheck from './RozkladCheck.svelte';

	/**
	 * Phase 22 (C4, the pilot teacher's prototype: "Importuj gotowy rozkład - wczytaj Excel, Word lub wklej
	 * tabelę"): a table copied from Excel or Word - "Temat lekcji · Godziny", one topic per row,
	 * with or without its header - pasted here, read by its columns on the server and shown in the
	 * check list ("Sprawdź wklejony rozkład"). Nothing is saved before "Utwórz plan".
	 */
	type Parsed = { topics: { topic: string; hours: number }[]; numbering: number };
	let {
		classId,
		hasPlan,
		onimported,
		onfail
	}: { classId: string; hasPlan: boolean; onimported: () => void; onfail: (e: unknown) => void } = $props();

	let open = $state(false);
	let pasted = $state('');
	let checked = $state<string | null>(null);
	let found = $state(0);
	let busy = $state(false);
	let status = $state('');

	async function check() {
		busy = true;
		status = '';
		try {
			const r = await api<Parsed>('POST', '/api/rozklad/parse', { text: pasted });
			if (!r.topics.length) {
				status = t('programme.pasteNone');
				return;
			}
			found = r.topics.length;
			checked = asLines(r.topics);
		} catch (e) {
			onfail(e);
		} finally {
			busy = false;
		}
	}

	function imported() {
		checked = null;
		pasted = '';
		status = t('programme.importDone');
		onimported();
	}
</script>

<details class="paste" bind:open>
	<summary>{t('programme.pasteTitle')}</summary>
	{#if checked === null}
		<p class="muted">{t('programme.pasteLead')}</p>
		<label class="sr" for="paste-{classId}">{t('programme.pasteTitle')}</label>
		<textarea id="paste-{classId}" bind:value={pasted} rows="8" placeholder={t('programme.pastePlaceholder')}></textarea>
		<div class="row">
			<button type="button" class="btn" onclick={check} disabled={busy || !pasted.trim()}>{t('programme.pasteCheck')}</button>
		</div>
	{:else}
		<p class="notice" role="status">{t('programme.importFound', { n: found })}</p>
		<RozkladCheck
			id="paste-check-{classId}"
			{classId}
			{hasPlan}
			initial={checked}
			source=""
			replaceAsk={t('programme.pasteReplace')}
			oncancel={() => (checked = null)}
			onimported={imported}
			{onfail}
		/>
	{/if}
	{#if status}<p class="muted" role="status">{status}</p>{/if}
</details>

<style>
	.paste { margin-top: 0.9rem; display: grid; gap: 0.5rem; }
	summary { cursor: pointer; font-weight: 550; }
	.paste p { margin: 0.4rem 0; }
	textarea { width: 100%; min-height: 9rem; font-family: inherit; }
	.row { display: flex; gap: 0.6rem; flex-wrap: wrap; margin-top: 0.5rem; }
	.sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); white-space: nowrap; }
</style>
