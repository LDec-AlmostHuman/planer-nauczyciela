<script lang="ts">
	import { untrack } from 'svelte';
	import { api } from '#lib/api.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { lineHours } from '#lib/plan-topics.ts';
	import type { Snippet } from 'svelte';

	/**
	 * Phase 17 / 22 (C4): the check list of a rozkład read from a file or pasted as a table - one
	 * topic per line, editable, with the count of topics and hours - and "Utwórz plan". Nothing is
	 * saved before the teacher approves it (the pilot teacher's prototype: "Zmiany wymagają zatwierdzenia").
	 */
	let {
		id,
		classId,
		hasPlan,
		initial,
		source,
		replaceAsk,
		extra,
		oncancel,
		onimported,
		onfail
	}: {
		id: string;
		classId: string;
		hasPlan: boolean;
		/** The lines read (`asLines`). */
		initial: string;
		/** File name shown in the plan; empty for a pasted table. */
		source: string;
		/** The question before replacing an existing plan. */
		replaceAsk: string;
		/** More buttons next to "Utwórz plan" (e.g. OCR again). */
		extra?: Snippet;
		oncancel: () => void;
		onimported: () => void;
		onfail: (e: unknown) => void;
	} = $props();

	// Private copy; the parent re-creates the list after a new reading.
	let topics = $state(untrack(() => initial));
	let busy = $state(false);
	const lines = $derived(topics.split('\n').map((l) => l.trim()).filter(Boolean));
	const hours = $derived(lines.reduce((s, l) => s + lineHours(l), 0));

	async function create() {
		if (!lines.length) return;
		if (hasPlan && !confirm(replaceAsk)) return;
		busy = true;
		try {
			await api('POST', `/api/classes/${classId}/programme/import`, { topics: lines, source, replace: hasPlan });
			onimported();
		} catch (e) {
			onfail(e);
		} finally {
			busy = false;
		}
	}
</script>

<div class="field">
	<label for={id}>{t('programme.importTopics')}</label>
	<p class="muted hint">{t('programme.importHoursHint')}</p>
	<textarea {id} bind:value={topics} rows="12"></textarea>
	<p class="muted hint" aria-live="polite">{t('programme.importTotals', { n: lines.length, h: hours })}</p>
</div>
<div class="row">
	<button type="button" class="btn" onclick={create} disabled={busy || lines.length === 0}>
		{t('programme.importCreate', { n: lines.length })}
	</button>
	{@render extra?.()}
	<button type="button" class="btn secondary" onclick={oncancel} disabled={busy}>{t('common.cancel')}</button>
</div>

<style>
	.field p { margin: 0; }
	.hint { font-size: 0.85rem; }
	.row { display: flex; gap: 0.6rem; flex-wrap: wrap; }
	textarea { min-height: 14rem; }
</style>
