<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { VademecumContent } from '#lib/studio-types.ts';
	import TextField from './TextField.svelte';

	let { content = $bindable() }: { content: VademecumContent } = $props();
</script>

<TextField bind:value={content.title} id="vm-title" label={t('studio.materialTitle')} />
{#each content.sections as s, i (i)}
	<fieldset>
		<legend>{t('studio.sectionNo', { n: i + 1 })}</legend>
		<TextField bind:value={s.title} id="vm-{i}-title" label={t('studio.sectionTitle')} />
		{#each s.items as item, j (j)}
			<div class="item">
				<TextField bind:value={item.term} id="vm-{i}-{j}-term" label={t('studio.term')} />
				<TextField bind:value={item.explanation} id="vm-{i}-{j}-expl" label={t('studio.termExplanation')} area />
				<TextField bind:value={item.example} id="vm-{i}-{j}-ex" label={t('studio.termExample')} />
			</div>
		{/each}
	</fieldset>
{/each}

<style>
	.item { border-top: 1px solid var(--border); padding-top: 0.6rem; }
</style>
