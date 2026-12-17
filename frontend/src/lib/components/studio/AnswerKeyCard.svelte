<script lang="ts">
	import { apiHref } from '#lib/demo.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { exportFiles } from '#lib/studio.ts';
	import type { Design, MaterialKind } from '#lib/studio-types.ts';
	import AnswerKeyView from './view/AnswerKeyView.svelte';

	/** Phase 21: the answer key's tab - built from the other materials, so only the view and the
	 * download (no edit, approval or "create again" of its own). */
	let { design, scope }: { design: Design; scope: MaterialKind[] } = $props();
	const files = exportFiles('answer_key');
</script>

<article class="key">
	<p class="downloads">
		<span class="muted">{t('studio.download')}</span>
		{#each files as f (f.file)}
			<a class="btn secondary" href={apiHref(`/api/studio/designs/${design.id}/export/${f.file}`)} download>{t(f.label)}</a>
		{/each}
	</p>
	<AnswerKeyView materials={design.materials} {scope} />
</article>

<style>
	.downloads { display: flex; gap: 0.5rem; align-items: center; flex-wrap: wrap; margin: 0 0 0.6rem; }
	.downloads .btn { padding: 0.3rem 0.8rem; font-size: 0.9rem; }
</style>
