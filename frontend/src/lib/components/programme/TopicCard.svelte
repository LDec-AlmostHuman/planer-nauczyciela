<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { studioStore } from '#lib/plan-studio.svelte.ts';
	import { seqRange, topicDesign } from '#lib/plan-topics.ts';
	import type { Lesson } from '#lib/types.ts';
	import LessonCard from './LessonCard.svelte';

	/**
	 * Phase 22 (C3, the pilot teacher's rozkład: "Temat · 2 godz."): one topic of the plan - a single lesson as
	 * before, or a card with the topic, its hours and the lesson numbers, holding one card per hour
	 * (each hour keeps its own goals and course).
	 */
	let {
		hours,
		joinable,
		onsaved,
		onfail
	}: {
		hours: Lesson[];
		/** The topic may join the one before (same dział, four hours at most together). */
		joinable: boolean;
		onsaved: (l: Lesson) => void;
		onfail: (e: unknown) => void;
	} = $props();

	// Phase 22 (C5): the topic's studio design, shown on its first hour with the studio button.
	const design = $derived(topicDesign(hours, studioStore.byLesson));
</script>

{#if hours.length === 1}
	<LessonCard lesson={hours[0]} {joinable} {design} {onsaved} {onfail} />
{:else}
	<section class="topic" aria-label={hours[0].topic}>
		<header>
			<strong>{hours[0].topic}</strong>
			<span class="badge">{t('plan.topicHours', { n: hours.length })}</span>
			<span class="muted">{t('plan.lessonsRange', { from: hours[0].seq, to: hours[hours.length - 1].seq })}</span>
		</header>
		<div class="hours" data-range={seqRange(hours)}>
			{#each hours as l, i (l.id)}
				<LessonCard lesson={l} hour={i + 1} of={hours.length} joinable={i === 0 && joinable} {design} {onsaved} {onfail} />
			{/each}
		</div>
	</section>
{/if}

<style>
	.topic { border: 1px solid var(--border); border-radius: var(--radius); padding: 0.6rem 0.75rem 0.75rem; }
	header { display: flex; gap: 0.5rem; flex-wrap: wrap; align-items: baseline; margin-bottom: 0.5rem; }
	.hours { display: grid; gap: 0.5rem; }
</style>
