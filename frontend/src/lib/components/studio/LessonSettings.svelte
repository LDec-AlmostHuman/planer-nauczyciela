<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { DIFFICULTIES, label, METHODS, type WizardDraft } from '#lib/studio.ts';
	import { atLeast } from '#lib/studio-level.ts';
	import { uiLevel } from '#lib/ui-level.ts';

	/** Phase 21 (the pilot teacher's lesson fields, shown at every level): difficulty in his three levels, and
	 * the teaching method from his list or the teacher's own ("nie możemy zamykać takiego katalogu").
	 * Phase 24 A (one "Dostosuj" taxonomy): the list holds the former lesson forms too, each option
	 * once. "Powtórzenie wiadomości" is the stage "powtarza materiał" - offered here only at the
	 * simple level, where the stage is hidden; from standard on the stage field says it. */
	let { draft = $bindable() }: { draft: WizardDraft } = $props();

	const simple = $derived(!atLeast(uiLevel(), 'standard'));

	// A revision chosen at the simple level moves into the stage once the stage field shows.
	$effect(() => {
		if (!simple && draft.method === 'revision') {
			draft.method = 'auto';
			draft.knowledge_level = 'revise';
		}
	});
</script>

<div class="grid">
	<div class="field">
		<label for="w-diff">{t('studio.difficulty')}</label>
		<select id="w-diff" bind:value={draft.difficulty}>
			<option value="auto">{t('studio.diff_auto')}</option>
			{#each DIFFICULTIES as x (x)}<option value={x}>{label('diff', x)}</option>{/each}
		</select>
	</div>
	<div class="field">
		<label for="w-method">{t('studio.method')}</label>
		<select id="w-method" bind:value={draft.method}>
			<option value="auto">{t('studio.method_auto')}</option>
			{#each METHODS as m (m)}<option value={m}>{label('method', m)}</option>{/each}
			{#if simple}<option value="revision">{label('method', 'revision')}</option>{/if}
			<option value="own">{t('studio.method_own')}</option>
		</select>
	</div>
</div>
{#if draft.method === 'own'}
	<div class="field">
		<label for="w-own-method">{t('studio.ownMethod')}</label>
		<input id="w-own-method" bind:value={draft.own_method} maxlength="120" placeholder={t('studio.ownMethodPlaceholder')} />
	</div>
{/if}

<style>
	.grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(240px, 1fr)); gap: 0 1rem; }
</style>
