<script lang="ts">
	import { onDestroy } from 'svelte';
	import { fade } from 'svelte/transition';
	import { t } from '#lib/i18n/translations.ts';
	import { speak, speechAvailable, stopSpeech } from '#lib/speech.ts';
	import { sceneSeconds } from '#lib/studio-media.ts';
	import type { AnimationContent } from '#lib/studio-types.ts';

	/**
	 * Phase 12 (CR-03) player of the start animation: one scene at a time with a fade, automatic
	 * advance after the scene's seconds, optional narration by the browser's speech synthesis
	 * (pl-PL, off by default, stopped on pause and when the player goes away).
	 */
	let { content, index = $bindable(0) }: { content: AnimationContent; index?: number } = $props();

	let playing = $state(false);
	let voice = $state(false);
	const canSpeak = speechAvailable();
	const total = $derived(content.scenes.length);
	const scene = $derived(content.scenes[Math.min(index, total - 1)] ?? null);

	// Automatic advance: each scene stays for its own seconds; playback stops after the last one.
	$effect(() => {
		if (!playing || !scene) return;
		const at = index;
		const timer = setTimeout(() => {
			if (at + 1 < total) index = at + 1;
			else playing = false;
		}, sceneSeconds(scene) * 1000);
		return () => clearTimeout(timer);
	});

	// Narration of the current scene while playing with the voice on; silence otherwise.
	$effect(() => {
		if (playing && voice && scene) speak(scene.narration);
		else stopSpeech();
	});

	onDestroy(stopSpeech);

	function toggle() {
		if (!playing && index >= total - 1) index = 0;
		playing = !playing;
	}

	function go(to: number) {
		index = Math.max(0, Math.min(total - 1, to));
	}
</script>

{#if scene}
	<div class="player">
		<div class="stage" aria-live="polite">
			{#key index}
				<div class="scene" in:fade={{ duration: 400 }}>
					<p class="screen">{scene.on_screen_text}</p>
					{#if scene.visual}<p class="visual muted">{t('studio.animVisual')} {scene.visual}</p>{/if}
				</div>
			{/key}
			<span class="no muted">{t('studio.animSceneOf', { n: index + 1, total })}</span>
		</div>
		{#if scene.narration}
			<p class="narration"><span class="muted">{t('studio.animNarration')}</span> {scene.narration}</p>
		{/if}
		<div class="controls">
			<button type="button" class="btn secondary" onclick={() => go(index - 1)} disabled={index === 0}>{t('studio.animPrev')}</button>
			<button type="button" class="btn" onclick={toggle}>{playing ? t('studio.animPause') : t('studio.animPlay')}</button>
			<button type="button" class="btn secondary" onclick={() => go(index + 1)} disabled={index >= total - 1}>
				{t('studio.animNext')}
			</button>
			<button type="button" class="btn secondary" onclick={() => go(0)} disabled={index === 0}>{t('studio.animRestart')}</button>
			{#if canSpeak}
				<label class="check"><input type="checkbox" bind:checked={voice} /> {t('studio.animSpeech')}</label>
			{/if}
		</div>
		{#if !canSpeak}<p class="muted">{t('studio.animSpeechMissing')}</p>{/if}
	</div>
{/if}

<style>
	.player { display: grid; gap: 0.6rem; }
	.stage {
		position: relative; aspect-ratio: 16 / 9; display: grid; place-items: center; padding: 1.5rem;
		border: 1px solid var(--border); border-radius: 8px; background: var(--accent-soft); overflow: hidden;
	}
	.scene { display: grid; gap: 0.75rem; text-align: center; max-width: 40rem; }
	.screen { margin: 0; font-size: clamp(1.3rem, 4vw, 2.2rem); font-weight: 650; line-height: 1.25; overflow-wrap: anywhere; }
	.visual { margin: 0; }
	.no { position: absolute; top: 0.4rem; right: 0.7rem; font-size: 0.8rem; }
	.narration { margin: 0; }
	.controls { display: flex; flex-wrap: wrap; gap: 0.5rem 0.75rem; align-items: center; }
	.controls .btn { padding: 0.35rem 0.85rem; }
	.check { display: flex; gap: 0.4rem; align-items: center; }
</style>
