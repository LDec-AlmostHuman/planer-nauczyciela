<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { animationInRange, newScene, SCENES_MAX, SCENES_MIN, totalSeconds } from '#lib/studio-media.ts';
	import type { AnimationContent } from '#lib/studio-types.ts';
	import NumberField from './NumberField.svelte';
	import TextField from './TextField.svelte';

	/** Phase 12 (CR-03): storyboard editor - scenes with seconds, on-screen text, picture, narration. */
	let { content = $bindable() }: { content: AnimationContent } = $props();

	const total = $derived(totalSeconds(content));
	const inRange = $derived(animationInRange(content));

	function add(at: number) {
		content.scenes.splice(at + 1, 0, newScene());
	}

	function remove(at: number) {
		content.scenes.splice(at, 1);
	}
</script>

<TextField bind:value={content.title} id="an-title" label={t('studio.animTitle')} />
<p class={inRange ? 'muted' : 'notice warn'}>
	{t('studio.animTotals', { count: content.scenes.length, s: total })}
	{#if !inRange}{t('studio.animOutOfRange')}{/if}
</p>
{#each content.scenes as s, i (i)}
	<fieldset>
		<legend>{t('studio.animSceneNo', { n: i + 1 })}</legend>
		<NumberField bind:value={s.seconds} id="an-{i}-sec" label={t('studio.animSecondsEdit')} max={180} />
		<TextField bind:value={s.on_screen_text} id="an-{i}-screen" label={t('studio.animOnScreenEdit')} />
		<TextField bind:value={s.visual} id="an-{i}-visual" label={t('studio.animVisualEdit')} area />
		<TextField bind:value={s.narration} id="an-{i}-narr" label={t('studio.animNarrationEdit')} area />
		<div class="row">
			<button type="button" class="btn secondary" onclick={() => add(i)} disabled={content.scenes.length >= SCENES_MAX}>
				{t('studio.animAddScene')}
			</button>
			<button type="button" class="btn secondary" onclick={() => remove(i)} disabled={content.scenes.length <= SCENES_MIN}>
				{t('studio.animRemoveScene')}
			</button>
		</div>
	</fieldset>
{/each}
{#if !content.scenes.length}
	<button type="button" class="btn secondary" onclick={() => add(-1)}>{t('studio.animAddScene')}</button>
{/if}

<style>
	.row { display: flex; gap: 0.5rem; flex-wrap: wrap; }
	.row .btn { padding: 0.3rem 0.8rem; font-size: 0.9rem; }
	p { margin: 0 0 0.9rem; }
</style>
