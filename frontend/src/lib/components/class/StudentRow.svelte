<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { needLabel, supportLabel } from '#lib/roster.ts';
	import type { Student } from '#lib/roster-types.ts';

	/** Phase 12 (CR-01): one student on the list - name, need chips, support level, IPET, note. */
	let {
		student,
		actions,
		disabled,
		onedit,
		ondelete
	}: {
		student: Student;
		/** Edit and delete buttons (hidden in the static demo). */
		actions: boolean;
		disabled: boolean;
		onedit: () => void;
		ondelete: () => void;
	} = $props();
</script>

<div class="row">
	<div class="who">
		<span class="name">{student.name}</span>
		{#if student.ipet}<span class="badge warn">{t('roster.ipetBadge')}</span>{/if}
		{#each student.needs as code (code)}<span class="badge">{needLabel(code)}</span>{/each}
		{#if student.support !== 'none'}<span class="muted">{supportLabel(student.support)}</span>{/if}
	</div>
	{#if actions}
		<div class="actions">
			<button type="button" class="btn secondary" onclick={onedit} {disabled}>{t('roster.edit')}</button>
			<button type="button" class="btn secondary" onclick={ondelete} {disabled}>{t('roster.delete')}</button>
		</div>
	{/if}
</div>
{#if student.note}<p class="muted note">{student.note}</p>{/if}

<style>
	.row { display: flex; justify-content: space-between; gap: 0.5rem 1rem; flex-wrap: wrap; align-items: center; }
	.who { display: flex; flex-wrap: wrap; gap: 0.3rem 0.5rem; align-items: center; min-width: 0; }
	.name { font-weight: 550; overflow-wrap: anywhere; }
	.actions { display: flex; gap: 0.4rem; }
	.actions .btn { padding: 0.2rem 0.65rem; font-size: 0.85rem; }
	.note { margin: 0.2rem 0 0; overflow-wrap: anywhere; }
</style>
