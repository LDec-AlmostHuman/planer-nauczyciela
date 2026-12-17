<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { NoteContent } from '#lib/studio-types.ts';
	import LinesField from './LinesField.svelte';
	import TextField from './TextField.svelte';

	/** Phase 21: the pupils' note - sections of points, the "słowniczek", "Zapamiętaj". Phase 22:
	 * each section's explanation in paragraphs (the pilot teacher's "Teoria"). */
	let { content = $bindable() }: { content: NoteContent } = $props();
</script>

<TextField bind:value={content.title} id="nt-title" label={t('studio.materialTitle')} />
{#each content.sections as s, i (i)}
	<fieldset>
		<legend>{t('studio.sectionNo', { n: i + 1 })}</legend>
		<TextField bind:value={s.title} id="nt-{i}-title" label={t('studio.sectionTitle')} />
		<TextField bind:value={s.text} id="nt-{i}-text" label={t('studio.noteText')} area tall />
		<LinesField bind:value={s.points} id="nt-{i}-points" label={t('studio.notePoints')} />
	</fieldset>
{/each}
{#if content.terms?.length}
	<fieldset>
		<legend>{t('studio.noteTerms')}</legend>
		{#each content.terms as term, j (j)}
			<div class="item">
				<TextField bind:value={term.term} id="nt-t{j}-term" label={t('studio.term')} />
				<TextField bind:value={term.explanation} id="nt-t{j}-expl" label={t('studio.termExplanation')} area />
				<TextField bind:value={term.example} id="nt-t{j}-ex" label={t('studio.termExample')} />
			</div>
		{/each}
	</fieldset>
{/if}
<LinesField bind:value={content.remember} id="nt-remember" label={t('studio.noteRemember')} />

<style>
	.item { border-top: 1px solid var(--border); padding-top: 0.6rem; }
</style>
