<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { MaterialsQa } from '#lib/types.ts';

	/** Numbered questions; each answer stays hidden until the teacher expands it. */
	let { items }: { items: MaterialsQa[] } = $props();
</script>

{#if items.length}
	<ol>
		{#each items as q, i (i)}
			<li>
				<p class="text">{q.question}</p>
				<details>
					<summary class="muted">{t('materials.showAnswer')}</summary>
					<p class="text">{q.answer}</p>
				</details>
			</li>
		{/each}
	</ol>
{:else}
	<p class="muted">{t('materials.empty')}</p>
{/if}

<style>
	ol { margin: 0 0 0.5rem; padding-left: 1.25rem; display: grid; gap: 0.4rem; }
	p { margin: 0 0 0.2rem; }
	summary { cursor: pointer; }
	.text { white-space: pre-line; }
</style>
