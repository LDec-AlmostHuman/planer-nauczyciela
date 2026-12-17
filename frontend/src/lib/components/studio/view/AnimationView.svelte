<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { itemAnchor } from '#lib/studio-items.ts';
	import { totalSeconds } from '#lib/studio-media.ts';
	import type { AnimationContent } from '#lib/studio-types.ts';
	import ItemTools from '../item/ItemTools.svelte';
	import AnimationPlayer from './AnimationPlayer.svelte';

	/**
	 * Phase 12 (CR-03): the AI notice, the player and the scene list (jump to a scene; item tools
	 * of Phase 09 per scene, path `/scenes/{i}`).
	 */
	let { content }: { content: AnimationContent } = $props();

	let index = $state(0);
</script>

<p class="notice warn">{t('studio.animNotice')}</p>
{#if content.title}<h4>{content.title}</h4>{/if}
{#if content.scenes.length}
	<AnimationPlayer {content} bind:index />
	<h4 class="list-title">{t('studio.animScenes')}</h4>
	<p class="muted">{t('studio.animTotals', { count: content.scenes.length, s: totalSeconds(content) })}</p>
	<ol class="scenes">
		{#each content.scenes as s, i (i)}
			<li id={itemAnchor('animation', `/scenes/${i}`)} class={i === index ? 'current' : ''}>
				<button type="button" class="jump" onclick={() => (index = i)} aria-current={i === index ? 'step' : undefined}>
					<span class="screen">{s.on_screen_text}</span>
					<span class="muted">{t('studio.animSeconds', { s: s.seconds })}</span>
				</button>
				{#if s.visual}<p class="muted">{t('studio.animVisual')} {s.visual}</p>{/if}
				{#if s.narration}<p>{s.narration}</p>{/if}
				<ItemTools path="/scenes/{i}" />
			</li>
		{/each}
	</ol>
{:else}
	<p class="muted">{t('studio.animEmpty')}</p>
{/if}

<style>
	h4 { margin: 0.75rem 0 0.5rem; font-size: 1rem; }
	.list-title { margin-top: 1.25rem; }
	.scenes { margin: 0; padding-left: 1.5rem; display: grid; gap: 0.5rem; }
	.scenes li { padding: 0.4rem 0.6rem; border-radius: 8px; border: 1px solid transparent; }
	.scenes li.current { border-color: var(--accent); background: var(--accent-soft); }
	.scenes p { margin: 0.2rem 0 0; }
	.jump {
		font: inherit; color: inherit; background: none; border: none; padding: 0; cursor: pointer; text-align: left;
		display: flex; gap: 0.75rem; flex-wrap: wrap; align-items: baseline;
	}
	.jump .screen { font-weight: 600; }
	.notice { margin-bottom: 0.5rem; }
</style>
