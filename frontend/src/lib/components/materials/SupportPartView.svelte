<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { MaterialsSupport } from '#lib/types.ts';
	import QaList from './QaList.svelte';

	/** Support ("korepetycje") part of one unit. */
	let { support }: { support: MaterialsSupport } = $props();
</script>

<h3>{t('materials.support')}</h3>

<h4>{t('materials.explanation')}</h4>
<p class="text">{support.explanation}</p>

<h4>{t('materials.workedExample')}</h4>
<p class="text">{support.worked_example}</p>

<h4>{t('materials.diagnostic')}</h4>
<QaList items={support.diagnostic} />

<h4>{t('materials.supportExercises')}</h4>
{#if support.exercises.length}
	<ol>
		{#each support.exercises as x, i (i)}
			<li>
				<span class="badge">{t('materials.level', { n: x.level })}</span>
				<p class="text">{x.question}</p>
				<details>
					<summary class="muted">{t('materials.showHint')}</summary>
					<p class="text">{x.hint}</p>
				</details>
				<details>
					<summary class="muted">{t('materials.showAnswer')}</summary>
					<p class="text">{x.answer}</p>
				</details>
			</li>
		{/each}
	</ol>
{:else}
	<p class="muted">{t('materials.empty')}</p>
{/if}

<h4>{t('materials.catchUp')}</h4>
<p class="text">{support.catch_up}</p>

<style>
	h3 { font-size: 1rem; margin: 1.25rem 0 0.25rem; }
	h4 { font-size: 0.95rem; margin: 1rem 0 0.35rem; }
	p { margin: 0 0 0.2rem; }
	ol { margin: 0 0 0.5rem; padding-left: 1.25rem; display: grid; gap: 0.5rem; }
	summary { cursor: pointer; }
	.text { white-space: pre-line; }
</style>
