<script lang="ts">
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { features } from '#lib/features.svelte.ts';
	import { fmtDate, t } from '#lib/i18n/translations.ts';
	import { planStore, todayIso } from '#lib/plan.svelte.ts';
	import { openLessonStudio, studioStore } from '#lib/plan-studio.svelte.ts';
	import { nextTopic, planCounts, seqRange, topicsOf } from '#lib/plan-topics.ts';
	import type { Programme } from '#lib/types.ts';

	/**
	 * Phase 22 (C5, the pilot teacher's prototype: the class home's "Następny krok"): the next topic to prepare
	 * and its dział, "Przygotuj kolejną lekcję" (the studio with the class, the topic, its hours
	 * and the plan lesson filled), and the counters - hours in the plan, lessons ready.
	 */
	let { programme, onfail }: { programme: Programme; onfail: (e: unknown) => void } = $props();

	const topics = $derived(topicsOf(planStore.lessons ?? []));
	const next = $derived(nextTopic(topics, studioStore.byLesson, todayIso()));
	const counts = $derived(planCounts(topics, studioStore.byLesson));
	const unit = $derived(next ? programme.outline?.units.find((u) => u.index === next[0].unit_index) : undefined);

	// Phase 22 (B7): the studio starts with a proposal - with a paid API key, after its tick.
	const cost = new CostGate();
	let opening = $state(false);
	async function prepare(): Promise<boolean> {
		if (!next) return false;
		opening = true;
		try {
			await openLessonStudio(next[0].id);
			return true;
		} catch (e) {
			onfail(e);
			return false;
		} finally {
			opening = false;
		}
	}
</script>

{#if planStore.lessons?.length}
	<section class="card next" aria-labelledby="next-step">
		<h2 id="next-step">{t('plan.nextTitle')}</h2>
		{#if next}
			{#if unit}<p class="muted">{t('programme.unit', { i: unit.index })}: {unit.title}</p>{/if}
			<p class="topic">
				<strong>{seqRange(next)}. {next[0].topic}</strong>
				{#if next.length > 1}<span class="badge">{t('plan.topicHours', { n: next.length })}</span>{/if}
				{#if next[0].date}<span class="muted">{fmtDate(next[0].date)}</span>{/if}
			</p>
			{#if !STATIC_DEMO}
				<div class="row">
					<CostConfirm gate={cost} disabled={opening} />
					<button type="button" class="btn" onclick={() => cost.go(prepare)} disabled={opening || !cost.ok}>
						{t('plan.nextPrepare')}
					</button>
				</div>
			{/if}
		{:else}
			<p>{t(counts.ready === counts.topics ? 'plan.nextAllReady' : 'plan.nextNoneLeft')}</p>
		{/if}
		<dl class="counts">
			<div>
				<dt>{t('plan.countHours')}</dt>
				<dd>{counts.hours} / {programme.total_slots}</dd>
			</div>
			{#if studioStore.loaded}
				<div>
					<dt>{t('plan.countReady')}</dt>
					<dd>{counts.ready} / {counts.topics}</dd>
				</div>
				{#if features.pupil_module}
					<!-- Phase 22 (D3, the pilot teacher's prototype: "w module ucznia"): reserved for Phase 23. -->
					<div>
						<dt>{t('plan.countShared')}</dt>
						<dd>{counts.shared} / {counts.topics}</dd>
					</div>
				{/if}
			{/if}
		</dl>
	</section>
{/if}

<style>
	h2 { margin: 0 0 0.4rem; font-size: 1.1rem; }
	p { margin: 0 0 0.5rem; }
	.topic { display: flex; gap: 0.5rem; flex-wrap: wrap; align-items: baseline; font-size: 1.05rem; }
	.row { display: flex; gap: 0.6rem; flex-wrap: wrap; align-items: center; }
	.counts { display: flex; gap: 0.75rem 2rem; flex-wrap: wrap; margin: 0.9rem 0 0; padding-top: 0.75rem; border-top: 1px solid var(--border); }
	.counts div { display: grid; gap: 0.1rem; }
	dt { font-size: 0.85rem; color: var(--muted); }
	dd { margin: 0; font-size: 1.25rem; font-weight: 600; font-variant-numeric: tabular-nums; }
</style>
