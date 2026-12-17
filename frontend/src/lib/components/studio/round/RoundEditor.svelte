<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { roundBody, roundReady, roundToDraft } from '#lib/student-round.ts';
	import type { Round, RoundInput } from '#lib/studio-types.ts';
	import RoundFields from './RoundFields.svelte';

	/**
	 * "Zmień pytanie" (Phase 11): edit the round before the first answer. The draft is copied once
	 * when the editor opens, so the 5-second refresh of the design never resets what is typed.
	 */
	let {
		round,
		busy,
		onsave,
		oncancel
	}: { round: Round; busy: boolean; onsave: (body: RoundInput) => void; oncancel: () => void } = $props();

	// Intentionally a one-time copy (see above); the editor is recreated each time it opens.
	// svelte-ignore state_referenced_locally
	let draft = $state(roundToDraft(round));

	function submit(e: SubmitEvent) {
		e.preventDefault();
		if (roundReady(draft)) onsave(roundBody(draft));
	}
</script>

<form class="editor" onsubmit={submit}>
	<RoundFields bind:round={draft} idPrefix="edit-round" />
	<div class="actions">
		<button type="submit" class="btn" disabled={busy || !roundReady(draft)}>{t('common.save')}</button>
		<button type="button" class="btn secondary" onclick={oncancel} disabled={busy}>{t('common.cancel')}</button>
	</div>
</form>

<style>
	.editor { border-top: 1px solid var(--border); padding-top: 1rem; margin-top: 0.5rem; }
	.actions { display: flex; gap: 0.75rem; flex-wrap: wrap; }
</style>
