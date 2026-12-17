<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { AdaptedContent } from '#lib/studio-types.ts';
	import LinesField from './LinesField.svelte';
	import TasksEditor from './TasksEditor.svelte';
	import TextField from './TextField.svelte';

	/** Phase 22 (the pilot teacher's "wersja dostosowana"): the plain-language sections, the steps and the
	 * simpler tasks. */
	let { content = $bindable() }: { content: AdaptedContent } = $props();
</script>

<TextField bind:value={content.title} id="ad-title" label={t('studio.materialTitle')} />
<p class="muted">{t('studio.adaptedLead')}</p>
{#each content.sections as s, i (i)}
	<fieldset>
		<legend>{t('studio.sectionNo', { n: i + 1 })}</legend>
		<TextField bind:value={s.title} id="ad-{i}-title" label={t('studio.sectionTitle')} />
		<TextField bind:value={s.text} id="ad-{i}-text" label={t('studio.noteText')} area />
		<LinesField bind:value={s.points} id="ad-{i}-points" label={t('studio.notePoints')} />
	</fieldset>
{/each}
<LinesField bind:value={content.steps} id="ad-steps" label={t('studio.adaptedStepsEdit')} />
<TasksEditor bind:tasks={content.tasks} prefix="ad" />
