<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { label, type WizardDraft } from '#lib/studio.ts';
	import { isGenerated, STYLE_NOTE_MAX, STYLE_PRESETS } from '#lib/studio-kinds.ts';
	import type { MaterialKind } from '#lib/studio-types.ts';

	/**
	 * Phase 21 (plan H7, the pilot teacher: "Scenariusz dla nauczyciela (wybierz wzór)"; "Jak chcesz żeby
	 * wyglądał scenariusz? ... nauczyciel może wpisać swoje wskazówki lub wziąć co proponuje AI"):
	 * under the chosen materials, a wzór for each one that has presets and "Jak ma wyglądać?" in
	 * the teacher's words for every one the assistant makes. The choice is remembered for the
	 * next lesson (by the backend, when the lesson is created).
	 */
	let { draft = $bindable() }: { draft: WizardDraft } = $props();

	const kinds = $derived(draft.pack_scope.filter(isGenerated));

	// Every chosen material has a wzór to bind to (the usual layout until the teacher picks one).
	$effect(() => {
		for (const k of kinds) if (!draft.styles[k]) draft.styles[k] = { preset: '', note: '' };
	});
</script>

{#if kinds.length}
	<fieldset class="styles">
		<legend>{t('studio.stylesTitle')}</legend>
		<p class="muted lead">{t('studio.stylesLead')}</p>
		{#each kinds.filter((k) => draft.styles[k]) as k (k)}
			{@const presets = STYLE_PRESETS[k as MaterialKind] ?? []}
			<div class="row">
				<span class="name">{label('kind', k)}</span>
				{#if presets.length}
					<select
						aria-label={t('studio.styleLabel', { kind: label('kind', k) })}
						bind:value={() => draft.styles[k].preset || 'standard', (v) => (draft.styles[k].preset = v === 'standard' ? '' : v)}
					>
						{#each presets as p (p)}<option value={p}>{label(`style_${k}`, p)}</option>{/each}
					</select>
				{/if}
				<details class="note" open={!!draft.styles[k].note}>
					<summary>{t('studio.styleNote')}</summary>
					<textarea
						id="style-{k}"
						aria-label={t('studio.styleNoteFor', { kind: label('kind', k) })}
						maxlength={STYLE_NOTE_MAX}
						placeholder={t('studio.styleNotePlaceholder')}
						bind:value={draft.styles[k].note}
					></textarea>
				</details>
			</div>
		{/each}
	</fieldset>
{/if}

<style>
	.styles { border: none; padding: 0; margin: 0 0 0.9rem; min-width: 0; }
	legend { font-size: 0.9rem; color: var(--muted); padding: 0; margin-bottom: 0.3rem; }
	.lead { font-size: 0.85rem; margin: 0 0 0.5rem; }
	.row { display: grid; grid-template-columns: minmax(9rem, 12rem) minmax(0, 14rem) 1fr; gap: 0.35rem 0.75rem; align-items: start; padding: 0.35rem 0; border-top: 1px solid var(--border); }
	.name { padding-top: 0.35rem; font-weight: 550; }
	.note summary { cursor: pointer; padding-top: 0.35rem; font-size: 0.9rem; }
	.note textarea { width: 100%; min-height: 3.5rem; margin-top: 0.3rem; }
	@media (max-width: 640px) {
		.row { grid-template-columns: 1fr; }
	}
</style>
