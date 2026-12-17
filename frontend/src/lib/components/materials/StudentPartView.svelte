<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { UnitMaterials } from '#lib/types.ts';
	import QaList from './QaList.svelte';

	/** Student pack part of one unit: summary, key terms and practice exercises. */
	let { content }: { content: UnitMaterials } = $props();
</script>

<h3>{t('materials.studentPart')}</h3>

<h4>{t('materials.summary')}</h4>
<p class="text">{content.summary}</p>

<h4>{t('materials.keyTerms')}</h4>
{#if content.key_terms.length}
	<dl>
		{#each content.key_terms as k, i (i)}
			<dt>{k.term}</dt>
			<dd>{k.definition}</dd>
		{/each}
	</dl>
{:else}
	<p class="muted">{t('materials.empty')}</p>
{/if}

<h4>{t('materials.exercises')}</h4>
<QaList items={content.exercises} />

<style>
	h3 { font-size: 1rem; margin: 1rem 0 0.25rem; }
	h4 { font-size: 0.95rem; margin: 1rem 0 0.35rem; }
	p { margin: 0 0 0.35rem; }
	dl { margin: 0 0 0.5rem; }
	dt { font-weight: 600; }
	dd { margin: 0 0 0.35rem 1.25rem; }
	.text { white-space: pre-line; }
</style>
