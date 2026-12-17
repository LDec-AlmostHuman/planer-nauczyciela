<script lang="ts">
	import { onMount } from 'svelte';
	import { periodLabel } from '#lib/catalog.ts';
	import { features } from '#lib/features.svelte.ts';
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import { joinable, shareTopic, topicsByPeriod, topicsOf } from '#lib/plan-topics.ts';
	import ReadingCover from '#lib/components/readings/ReadingCover.svelte';
	import { curriculumStore } from '#lib/curriculum.svelte.ts';
	import { unitListReadings } from '#lib/podstawa-readings.ts';
	import { findReading, loadReadings, readingsOf } from '#lib/readings.svelte.ts';
	import { focusLesson, hashLesson, loadPlan, planStore, replaceLesson } from '#lib/plan.svelte.ts';
	import { loadStudio } from '#lib/plan-studio.svelte.ts';
	import type { Lesson, Programme, Unit } from '#lib/types.ts';
	import PlanHeader from '../plan/PlanHeader.svelte';
	import TopicCard from './TopicCard.svelte';

	let {
		programme,
		zjazd,
		busy,
		onfail,
		onregenerate,
		onregenerateunit,
		onfill
	}: {
		programme: Programme;
		zjazd: boolean;
		busy: boolean;
		onfail: (e: unknown) => void;
		onregenerate: () => Promise<boolean>;
		onregenerateunit: (index: number) => Promise<boolean>;
		/** Phase 17: AI fill of the lessons imported from the teacher's rozkład (topics kept). */
		onfill: () => Promise<boolean>;
	} = $props();

	// Phase 10: lessons and plan counts live in the shared plan store (actions replace them in place).
	const lessons = $derived(planStore.lessons);

	onMount(async () => {
		// Set readings (lektury) for the covers; shared with the cards and the lesson editor.
		loadReadings().catch(onfail);
		// Phase 22 (C5): which topics are prepared in the studio (statuses, "Następny krok").
		loadStudio(programme.id);
		try {
			await loadPlan(programme);
		} catch (e) {
			onfail(e);
			return;
		}
		// Links from curriculum updates open the class page at a lesson (#lesson-no-N).
		const seq = hashLesson(location.hash);
		if (seq !== null) focusLesson(seq);
	});

	/** Lessons grouped by unit (outline order), then by teaching period; unit readings deduplicated.
	 * Phase 22 (C3): within a unit by topic - a topic of several hours is one card. */
	const groups = $derived(
		(programme.outline?.units ?? []).map((unit: Unit) => {
			const own = (lessons ?? []).filter((l) => l.unit_index === unit.index);
			const topics = topicsOf(own);
			const canJoin = new Set(topics.filter((h, k) => joinable(topics[k - 1], h)).map((h) => h[0].id));
			// Phase 25 B3: the podstawa lists' readings with no cover, by their text.
			const texts = unitListReadings(own, curriculumStore.doc?.readings, (c) => !!findReading(c));
			return { unit, periods: topicsByPeriod(topics), canJoin, readings: readingsOf(own), texts };
		})
	);

	const kind = $derived<'zjazd' | 'week'>(zjazd ? 'zjazd' : 'week');
	const msKey = (k: string) => `programme.ms_${k}` as TKey;

	// Phase 22 (C3): renaming one hour renames its topic (the server does the same).
	function replace(updated: Lesson) {
		replaceLesson(updated);
		if (planStore.lessons) planStore.lessons = shareTopic(planStore.lessons, updated);
	}
	// Lessons with a topic only (imported from the teacher's own rozkład, not filled in yet).
	const bare = $derived((lessons ?? []).filter((l) => !l.objectives.length && !l.activities.trim()).length);

	// Phase 16 (the pilot teacher did not understand "Wygeneruj dział ponownie"): ask in the page, explained.
	let confirmUnit = $state<number | null>(null);
	async function regenerateUnit(index: number): Promise<boolean> {
		confirmUnit = null;
		return onregenerateunit(index);
	}
	// Phase 22 (B7): each of the three asks the assistant - with a paid API key, after its own tick.
	const costFill = new CostGate();
	const costUnit = new CostGate();
	const costAll = new CostGate();
</script>

<h2>{t('programme.lessonsTitle')}</h2>
{#if programme.outline?.summary}
	<p class="lead">{programme.outline.summary}</p>
{/if}

{#if bare}
	<div class="notice warn fill" role="status">
		<p><strong>{t('programme.fillTitle', { n: bare })}</strong></p>
		<p>{t('programme.fillHint')}</p>
		<div class="row">
			<CostConfirm gate={costFill} disabled={busy} />
			<button type="button" class="btn" onclick={() => costFill.go(onfill)} disabled={busy || !costFill.ok}>{t('programme.fillButton')}</button>
		</div>
	</div>
{/if}

{#if lessons?.length && features.plan_tracking}
	<PlanHeader programmeId={programme.id} {onfail} />
{/if}

{#if !lessons}
	<p class="muted">{t('common.loading')}</p>
{:else if lessons.length === 0}
	<p class="muted">{t('programme.lessonsEmpty')}</p>
{:else}
	{#each groups as g (g.unit.index)}
		<section class="unit">
			<h3>
				{t('programme.unit', { i: g.unit.index })}: {g.unit.title}
				{#if g.unit.milestone}
					<span class="badge" title={t(msKey(g.unit.milestone.kind))}>{g.unit.milestone.title}</span>
				{/if}
				<button
					type="button"
					class="btn secondary unit-regen"
					onclick={() => (confirmUnit = g.unit.index)}
					disabled={busy}
					aria-expanded={confirmUnit === g.unit.index}
				>
					{t('programme.regenerateUnit')}
				</button>
			</h3>
			{#if confirmUnit === g.unit.index}
				<div class="notice warn regen" role="dialog" aria-label={t('programme.regenUnitTitle', { i: g.unit.index })}>
					<p><strong>{t('programme.regenUnitTitle', { i: g.unit.index })}</strong></p>
					<p>{t('programme.regenUnitBody')}</p>
					<div class="row">
						<CostConfirm gate={costUnit} disabled={busy} />
						<button
							type="button"
							class="btn"
							onclick={() => costUnit.go(() => regenerateUnit(g.unit.index))}
							disabled={busy || !costUnit.ok}
						>
							{t('programme.regenUnitYes')}
						</button>
						<button type="button" class="btn secondary" onclick={() => (confirmUnit = null)}>{t('common.cancel')}</button>
					</div>
				</div>
			{/if}
			{#if g.readings.length || g.texts.length}
				<p class="muted">{t('readings.unitReadings')}</p>
			{/if}
			{#if g.readings.length}
				<div class="covers">
					{#each g.readings as r (r.code)}
						<ReadingCover reading={r} size="large" />
					{/each}
				</div>
			{/if}
			{#if g.texts.length}
				<ul class="texts">
					{#each g.texts as r (r.code)}
						<li>{r.text}{#if r.obligatory}{' '}<span class="badge" title={t('readings.obligatoryHint')}>{t('readings.obligatory')}</span>{/if}</li>
					{/each}
				</ul>
			{/if}
			{#each g.periods as p (p.period)}
				{#if features.plan_tracking}<h4 class="muted">{periodLabel({ kind, index: p.period })}</h4>{/if}
				<div class="lessons">
					{#each p.topics as hours (hours[0].id)}
						<TopicCard {hours} joinable={g.canJoin.has(hours[0].id)} onsaved={replace} {onfail} />
					{/each}
				</div>
			{/each}
		</section>
	{/each}
{/if}

<div class="actions row">
	<CostConfirm gate={costAll} disabled={busy} />
	<button type="button" class="btn secondary" onclick={() => costAll.go(onregenerate)} disabled={busy || !costAll.ok}>{t('programme.regenerate')}</button>
</div>

<style>
	.unit { margin-bottom: 1.5rem; }
	h3 { font-size: 1.05rem; margin: 0 0 0.5rem; display: flex; gap: 0.5rem; flex-wrap: wrap; align-items: baseline; }
	h4 { font-size: 0.9rem; font-weight: 500; margin: 0.75rem 0 0.35rem; }
	.lessons { display: grid; gap: 0.5rem; }
	.lessons + .lessons { margin-top: 0.5rem; }
	.covers { display: flex; gap: 1rem; flex-wrap: wrap; margin: 0 0 1rem; }
	.texts { margin: 0 0 1rem; padding-left: 1.25rem; }
	.unit-regen { margin-left: auto; font-size: 0.85rem; padding: 0.25rem 0.75rem; }
	.actions { margin-top: 1rem; }
	.regen p, .fill p { margin: 0 0 0.4rem; }
	.row { display: flex; gap: 0.6rem; flex-wrap: wrap; align-items: center; }
</style>
