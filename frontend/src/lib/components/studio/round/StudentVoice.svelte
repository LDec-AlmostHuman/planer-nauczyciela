<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { prefLabel } from '#lib/student-round.ts';
	import type { StudentInput } from '#lib/studio-types.ts';
	import CountList from './CountList.svelte';

	/**
	 * "Głos uczniów" (Phase 11, CR-04): the summary of the students' answers the proposal was
	 * built from - exactly what the assistant received (visible questions and counts only).
	 */
	let { input }: { input: StudentInput } = $props();

	const byCount = <T extends { count: number }>(a: T, b: T) => b.count - a.count;
	const options = $derived(input.options.filter((o) => o.count > 0).sort(byCount));
	const prefs = $derived(
		input.preferences
			.filter((p) => p.count > 0)
			.sort(byCount)
			.map((p) => ({ label: prefLabel(p.code), count: p.count }))
	);
</script>

<div class="voice">
	<h4>{t('round.voiceTitle')}</h4>
	<p class="muted">{t('round.voiceResponses', { n: input.responses })}</p>
	{#if options.length}
		<div>
			<h5>{t('round.voiceOptions')}</h5>
			<CountList items={options} />
		</div>
	{/if}
	{#if prefs.length}
		<div>
			<h5>{t('round.voicePrefs')}</h5>
			<CountList items={prefs} />
		</div>
	{/if}
	{#if input.questions.length}
		<div>
			<h5>{t('round.voiceQuestions')}</h5>
			<ul>
				{#each input.questions as q, i (i)}<li>{q}</li>{/each}
			</ul>
		</div>
	{/if}
</div>

<style>
	.voice { display: grid; gap: 0.75rem; border-top: 1px solid var(--border); padding-top: 1rem; }
	.voice:first-child { border-top: none; padding-top: 0; }
	.voice p { margin: 0; }
	h4 { font-size: 0.95rem; margin: 0; }
	h5 { font-size: 0.9rem; margin: 0 0 0.35rem; color: var(--muted); font-weight: 600; }
	ul { margin: 0; padding-left: 1.25rem; }
</style>
