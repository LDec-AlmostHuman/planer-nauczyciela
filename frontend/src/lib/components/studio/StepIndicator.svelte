<script lang="ts">
	import { t, type TKey } from '#lib/i18n/translations.ts';

	/** The four steps of "Nowa lekcja"; steps 3 and 4 happen on the design page. */
	let { current }: { current: 1 | 2 | 3 | 4 } = $props();

	const STEPS: TKey[] = ['studio.step1', 'studio.step2', 'studio.step3', 'studio.step4'];
</script>

<ol class="steps" aria-label={t('studio.stepsLabel')}>
	{#each STEPS as key, i (key)}
		<li class:active={i + 1 === current} class:done={i + 1 < current} aria-current={i + 1 === current ? 'step' : undefined}>
			<span class="no">{i + 1}</span>
			<span class="name">{t(key)}</span>
		</li>
	{/each}
</ol>

<style>
	.steps { list-style: none; margin: 0 0 1.25rem; padding: 0; display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 0.5rem; }
	li { display: flex; gap: 0.45rem; align-items: center; color: var(--muted); font-size: 0.9rem; min-width: 0; }
	.no { flex: none; width: 1.7rem; height: 1.7rem; border-radius: 999px; display: grid; place-items: center; border: 1px solid var(--border); font-weight: 600; }
	.active { color: var(--text); font-weight: 600; }
	.active .no { background: var(--accent); color: var(--accent-text); border-color: var(--accent); }
	.done .no { background: var(--accent-soft); border-color: var(--accent); }
	/* Phones: numbers only, plus the name of the current step. */
	@media (max-width: 600px) {
		.steps { display: flex; }
		li { flex: none; }
		li.active { flex: 1 1 auto; }
		li:not(.active) .name { display: none; }
	}
</style>
