<script lang="ts">
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import { REQ_LEVELS } from '#lib/materials.ts';
	import type { Requirements } from '#lib/types.ts';

	/** Plan wynikowy of one unit: five labelled lists, from konieczne to wykraczające. */
	let { requirements }: { requirements: Requirements } = $props();

	const reqKey = (lv: string) => `materials.req_${lv}` as TKey;
</script>

<h3>{t('materials.requirements')}</h3>
{#each REQ_LEVELS as lv (lv)}
	<p class="muted">{t(reqKey(lv))}</p>
	{#if requirements[lv]?.length}
		<ul>
			{#each requirements[lv] as r, i (i)}
				<li>{r}</li>
			{/each}
		</ul>
	{:else}
		<p>{t('materials.empty')}</p>
	{/if}
{/each}

<style>
	h3 { font-size: 1rem; margin: 1.25rem 0 0.35rem; }
	p { margin: 0 0 0.25rem; }
	ul { margin: 0 0 0.5rem; padding-left: 1.25rem; }
</style>
