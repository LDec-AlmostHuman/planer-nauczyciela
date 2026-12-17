<script lang="ts">
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import { PREF_KEYS } from '#lib/pupil-class.ts';
	import { kept, learn, saveLearn } from '#lib/pupil-prefs.svelte.ts';

	/**
	 * Phase 23 Stage 1 (the pilot teacher's prototype: "Jak chcesz się uczyć?"): the four adaptations of the
	 * pupils' module - prosty język, instrukcje krok po kroku, większy tekst, tryb skupienia -
	 * chosen by the pupil and kept only on this device, or - Stage 3, signed in - with their number
	 * (`pupil-prefs.svelte.ts`).
	 */
	let { open = false }: { open?: boolean } = $props();
</script>

<details class="card learn" {open}>
	<summary>{t('pupilClass.learnTitle')}</summary>
	<p class="muted">{t(kept.where === 'number' ? 'adaptation.learnLeadNumber' : 'pupilClass.learnLead')}</p>
	{#if kept.failed}<p class="notice warn" role="status">{t('adaptation.learnFailed')}</p>{/if}
	<div class="prefs">
		{#each PREF_KEYS as k (k)}
			<label class="pref">
				<input type="checkbox" bind:checked={learn[k]} onchange={saveLearn} />
				<span>
					<strong>{t(`pupilClass.pref_${k}` as TKey)}</strong>
					<small class="muted">{t(`pupilClass.pref_${k}Hint` as TKey)}</small>
				</span>
			</label>
		{/each}
	</div>
</details>

<style>
	.learn { display: grid; gap: 0.6rem; }
	.learn p { margin: 0; }
	summary { font-weight: 700; font-size: 1.1rem; cursor: pointer; }
	.prefs { display: grid; gap: 0.5rem; grid-template-columns: repeat(auto-fit, minmax(14rem, 1fr)); }
	.pref { display: flex; gap: 0.6rem; align-items: flex-start; padding: 0.6rem 0.75rem; border: 1px solid var(--border); border-radius: var(--radius); cursor: pointer; }
	.pref input { margin-top: 0.25rem; width: 1.15rem; height: 1.15rem; flex: none; }
	.pref span { display: grid; gap: 0.15rem; }
	.pref:has(input:checked) { border-color: var(--accent); background: var(--accent-soft); }
</style>
