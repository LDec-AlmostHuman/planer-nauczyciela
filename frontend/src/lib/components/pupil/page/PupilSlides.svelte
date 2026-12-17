<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { PresentationContent } from '#lib/studio-types.ts';

	/** Phase 22 (D2): the presentation, one card per slide - without the teacher's notes. */
	let { content }: { content: PresentationContent } = $props();
</script>

<ol class="pp-slides">
	{#each content.slides as s, i (i)}
		<li class="pp-slide">
			<span class="pp-slide-no">{t('pupilPage.slide', { n: i + 1 })}</span>
			<h3>{s.title}</h3>
			{#if s.bullets.length}
				<ul>
					{#each s.bullets as b, j (j)}<li>{b}</li>{/each}
				</ul>
			{/if}
			{#if s.example}<p class="pp-example pp-text">{s.example}</p>{/if}
		</li>
	{/each}
</ol>
