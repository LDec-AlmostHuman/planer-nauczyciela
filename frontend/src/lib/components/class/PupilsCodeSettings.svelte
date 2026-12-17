<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { dayOf, endOfDay } from '#lib/pupil-class.ts';
	import type { ClassCodeView } from '#lib/pupil-class-types.ts';

	/**
	 * Phase 23 Stage 1: the class code's settings - an optional "Ważny do" (the end of that day in
	 * the teacher's own time) and "Sala lekcyjna", the meeting link pupils see (Teams, Meet, Zoom;
	 * https only, checked again on the server). Switching on and off is the card's own button.
	 */
	let {
		code,
		busy,
		onsave
	}: {
		code: ClassCodeView;
		busy: boolean;
		onsave: (body: { active: boolean; expires_at: string | null; meeting_url: string }) => Promise<boolean>;
	} = $props();

	let day = $state('');
	let meeting = $state('');
	let saved = $state(false);
	$effect.pre(() => {
		day = dayOf(code.expires_at);
		meeting = code.meeting_url ?? '';
	});
	const today = dayOf(new Date().toISOString());

	async function save(e: SubmitEvent) {
		e.preventDefault();
		saved = await onsave({ active: code.active, expires_at: day ? endOfDay(day) : null, meeting_url: meeting.trim() });
	}
</script>

<form class="settings" onsubmit={save}>
	<h3>{t('pupils.settingsTitle')}</h3>
	<label>
		<span>{t('pupils.expiresLabel')}</span>
		<input type="date" bind:value={day} min={today} oninput={() => (saved = false)} />
	</label>
	<label>
		<span>{t('pupils.meetingLabel')}</span>
		<input type="url" bind:value={meeting} placeholder="https://" maxlength="500" oninput={() => (saved = false)} />
		<small class="muted">{t('pupils.meetingHint')}</small>
	</label>
	<div class="actions">
		<button type="submit" class="btn secondary" disabled={busy}>{t('pupils.save')}</button>
		{#if saved}<span class="muted" role="status">{t('pupils.saved')}</span>{/if}
	</div>
</form>

<style>
	.settings { display: grid; gap: 0.6rem; padding-top: 0.75rem; border-top: 1px solid var(--border); }
	h3 { margin: 0; font-size: 1rem; }
	label { display: grid; gap: 0.25rem; }
	label span { font-weight: 600; font-size: 0.95rem; }
	input[type='date'] { max-width: 12rem; }
	.actions { display: flex; gap: 0.75rem; align-items: center; flex-wrap: wrap; }
</style>
