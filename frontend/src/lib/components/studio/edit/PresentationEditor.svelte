<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { PresentationContent } from '#lib/studio-types.ts';
	import LinesField from './LinesField.svelte';
	import TextField from './TextField.svelte';

	let { content = $bindable() }: { content: PresentationContent } = $props();
</script>

{#each content.slides as s, i (i)}
	<fieldset>
		<legend>{t('studio.slideNo', { n: i + 1 })}</legend>
		<TextField bind:value={s.title} id="pr-{i}-title" label={t('studio.slideTitle')} />
		<LinesField bind:value={s.bullets} id="pr-{i}-bullets" label={t('studio.slideBullets')} />
		<TextField bind:value={s.example} id="pr-{i}-ex" label={t('studio.slideExample')} area />
		<TextField bind:value={s.notes} id="pr-{i}-notes" label={t('studio.slideNotesEdit')} area />
	</fieldset>
{/each}
