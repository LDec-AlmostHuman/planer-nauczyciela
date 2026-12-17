<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { TestContent } from '#lib/studio-types.ts';
	import NumberField from './NumberField.svelte';
	import TextField from './TextField.svelte';

	/** Phase 21: the test's grading scale - each grade and the lowest share of the points for it. */
	let { scale = $bindable(), id }: { scale: TestContent['scale']; id: string } = $props();
</script>

<fieldset>
	<legend>{t('studio.testScale')}</legend>
	{#each scale as s, i (i)}
		<div class="row">
			<TextField bind:value={s.grade} id="{id}-scale-{i}-grade" label={t('studio.testGrade')} />
			<NumberField bind:value={s.from_percent} id="{id}-scale-{i}-pct" label={t('studio.testFromPercent')} max={100} />
		</div>
	{/each}
</fieldset>

<style>
	.row { display: grid; grid-template-columns: 2fr 1fr; gap: 0 0.75rem; }
</style>
