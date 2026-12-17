<script lang="ts">
	import { untrack } from 'svelte';
	import { t } from '#lib/i18n/translations.ts';
	import { NAME_MAX, NEED_CODES, needLabel, NOTE_MAX, SUPPORT_LEVELS, supportLabel } from '#lib/roster.ts';
	import type { StudentInput } from '#lib/roster-types.ts';

	/** Phase 12 (CR-01): add or edit one student - name, needs, support level, IPET, short note. */
	let {
		initial,
		id,
		busy,
		onsave,
		oncancel
	}: {
		initial: StudentInput;
		/** Prefix of the field ids (one form per student may be open). */
		id: string;
		busy: boolean;
		onsave: (s: StudentInput) => void;
		oncancel: () => void;
	} = $props();

	let draft = $state<StudentInput>(structuredClone(untrack(() => $state.snapshot(initial)) as StudentInput));

	function submit(e: SubmitEvent) {
		e.preventDefault();
		if (draft.name.trim()) onsave($state.snapshot(draft) as StudentInput);
	}
</script>

<form class="form" onsubmit={submit}>
	<div class="field">
		<label for="{id}-name">{t('roster.name')}</label>
		<input id="{id}-name" bind:value={draft.name} maxlength={NAME_MAX} required autocomplete="off" />
	</div>
	<fieldset>
		<legend>{t('roster.needs')}</legend>
		<div class="boxes">
			{#each NEED_CODES as code (code)}
				<label class="check"><input type="checkbox" value={code} bind:group={draft.needs} /> {needLabel(code)}</label>
			{/each}
		</div>
	</fieldset>
	<div class="grid">
		<div class="field">
			<label for="{id}-support">{t('roster.support')}</label>
			<select id="{id}-support" bind:value={draft.support}>
				{#each SUPPORT_LEVELS as level (level)}<option value={level}>{supportLabel(level)}</option>{/each}
			</select>
		</div>
		<label class="check ipet"><input type="checkbox" bind:checked={draft.ipet} /> {t('roster.ipet')}</label>
	</div>
	<div class="field">
		<label for="{id}-note">{t('roster.note')}</label>
		<textarea id="{id}-note" bind:value={() => draft.note ?? '', (v) => (draft.note = v)} maxlength={NOTE_MAX}></textarea>
		<span class="muted">{t('roster.noteHint')}</span>
	</div>
	<div class="actions">
		<button type="submit" class="btn" disabled={busy || !draft.name.trim()}>{t('roster.save')}</button>
		<button type="button" class="btn secondary" onclick={oncancel} disabled={busy}>{t('common.cancel')}</button>
	</div>
</form>

<style>
	.form { border: 1px solid var(--border); border-radius: var(--radius); padding: 0.85rem 1rem; margin: 0.5rem 0; }
	fieldset { border: none; padding: 0; margin: 0 0 0.9rem; min-width: 0; }
	legend { font-size: 0.9rem; color: var(--muted); padding: 0; margin-bottom: 0.3rem; }
	.boxes { display: flex; flex-wrap: wrap; gap: 0.35rem 1.25rem; }
	.check { display: flex; gap: 0.4rem; align-items: center; }
	.grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 0 1rem; align-items: center; }
	.ipet { margin-bottom: 0.9rem; }
	textarea { min-height: 4rem; }
	.actions { display: flex; gap: 0.75rem; flex-wrap: wrap; }
</style>
