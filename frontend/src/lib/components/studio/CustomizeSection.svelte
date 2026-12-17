<script lang="ts">
	import { onMount } from 'svelte';
	import { features, loadFeatures } from '#lib/features.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { CHECKS, EXERCISES, label, type WizardDraft } from '#lib/studio.ts';
	import { atLeast } from '#lib/studio-level.ts';
	import { packChoices } from '#lib/studio-media.ts';
	import PackStyles from './PackStyles.svelte';
	import type { UiLevel } from '#lib/types.ts';

	/** Collapsed "Dostosuj": knowledge check, exercise types and pack scope.
	 * Phase 21: the knowledge check from the standard level on, the exercise types only in
	 * advanced; difficulty moved to the always visible LessonSettings. Phase 24 A: the lesson form
	 * joined the teaching method there (one taxonomy). */
	let { draft = $bindable(), level }: { draft: WizardDraft; level: UiLevel } = $props();

	const std = $derived(atLeast(level, 'standard'));
	const adv = $derived(atLeast(level, 'advanced'));

	// Phase 12 (CR-03): "Animacja" is offered only while the multimedia feature is on (never by default).
	const kinds = $derived(packChoices(features.multimedia));

	onMount(() => {
		loadFeatures();
	});

	$effect(() => {
		if (features.loaded && draft.pack_scope.some((k) => !kinds.includes(k)))
			draft.pack_scope = draft.pack_scope.filter((k) => kinds.includes(k));
	});
</script>

<details>
	<summary>{t('studio.customize')}</summary>
	<div class="body">
		{#if std}
			<div class="grid">
				<div class="field">
					<label for="w-check">{t('studio.checkType')}</label>
					<select id="w-check" bind:value={draft.check_type}>
						<option value="auto">{t('studio.check_auto')}</option>
						{#each CHECKS as c (c)}<option value={c}>{label('check', c)}</option>{/each}
					</select>
				</div>
			</div>
		{/if}
		{#if adv}
			<fieldset>
				<legend>{t('studio.exerciseTypes')}</legend>
				<div class="boxes">
					{#each EXERCISES as x (x)}
						<label class="check">
							<input type="checkbox" value={x} bind:group={draft.exercise_types} />
							{label('ex', x)}
						</label>
					{/each}
				</div>
				<!-- Phase 27 (the pilot teacher: "zaznaczyłem zadania, a nie ma ich w materiałach"). -->
				<small class="muted">{t('studio.exerciseHint')}</small>
			</fieldset>
		{/if}
		{#if std}
			<!-- Phase 27 (the pilot teacher: "nie prosiłem o to"): references to culture are the teacher's choice. -->
			<label class="check culture">
				<input type="checkbox" bind:checked={draft.culture} />
				<span>{t('studio.culture')}<small class="muted">{t('studio.cultureHint')}</small></span>
			</label>
		{/if}
		<fieldset>
			<legend>{t('studio.packScope')}</legend>
			<div class="boxes">
				{#each kinds as k (k)}
					<label class="check">
						<input type="checkbox" value={k} bind:group={draft.pack_scope} />
						{label('kind', k)}
					</label>
				{/each}
			</div>
			{#if !draft.pack_scope.length}
				<p class="muted">{t('studio.packScopeEmpty')}</p>
			{/if}
		</fieldset>
		<!-- Phase 21 (the pilot teacher: "wybierz wzór"): at every level, under the chosen materials. -->
		<PackStyles bind:draft />
	</div>
</details>

<style>
	details { border: 1px solid var(--border); border-radius: var(--radius); padding: 0.6rem 1rem; }
	summary { cursor: pointer; font-weight: 550; }
	.body { margin-top: 0.75rem; }
	.grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 0 1rem; }
	fieldset { border: none; padding: 0; margin: 0 0 0.9rem; min-width: 0; }
	legend { font-size: 0.9rem; color: var(--muted); padding: 0; margin-bottom: 0.3rem; }
	.boxes { display: flex; flex-wrap: wrap; gap: 0.35rem 1.25rem; }
	.check { display: flex; gap: 0.4rem; align-items: center; }
	.culture { align-items: flex-start; margin-bottom: 0.9rem; }
	.culture input { margin-top: 0.25rem; }
	.culture span { display: grid; gap: 0.15rem; }
</style>
