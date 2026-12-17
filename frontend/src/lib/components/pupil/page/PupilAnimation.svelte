<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { AnimationContent } from '#lib/studio-types.ts';

	/** Phase 22 (D2): the animation's scenes as text - what is on screen and what is said. */
	let { content }: { content: AnimationContent } = $props();
</script>

{#if content.title}<h3>{content.title}</h3>{/if}
<h4>{t('pupilPage.scenes')}</h4>
<ol>
	{#each content.scenes as s, i (i)}
		<li>
			<p><strong>{s.on_screen_text}</strong> <span class="pp-muted">({t('pupilPage.seconds', { n: s.seconds })})</span></p>
			<p class="pp-text">{s.narration}</p>
		</li>
	{/each}
</ol>
