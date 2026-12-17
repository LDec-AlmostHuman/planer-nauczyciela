<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { planStore } from '#lib/plan.svelte.ts';
	import { seqRange, topicsOf } from '#lib/plan-topics.ts';
	import type { Outline } from '#lib/types.ts';
	import ClassFiles from './ClassFiles.svelte';

	/**
	 * Phase 16 (the pilot teacher): rozkład materiału instead of the Gantt chart - topics and the number of
	 * hours in each unit, without weekdays ("bez rozkładania ich na dni tygodnia, bo to się
	 * ciągle zmienia"), plus the teacher's own rozkład as a file.
	 */
	let {
		outline,
		classId,
		owner,
		hasPlan,
		onimported,
		onfail
	}: {
		outline: Outline | null;
		classId: string;
		owner: boolean;
		hasPlan: boolean;
		onimported: () => void;
		onfail: (e: unknown) => void;
	} = $props();

	const lessons = $derived(planStore.lessons ?? []);
	const units = $derived(outline?.units ?? []);
	const total = $derived(lessons.length || units.reduce((s, u) => s + u.lessons, 0));
	const own = (index: number) => lessons.filter((l) => l.unit_index === index);
</script>

<section class="card">
	<h2>{t('programme.rozkladTitle')}</h2>
	{#if units.length}
		<p class="muted">{t('programme.rozkladLead')}</p>
		<ul class="units">
			{#each units as u (u.index)}
				{@const hours = own(u.index)}
				<li>
					<details>
						<summary>
							<span class="row">
								<span>{t('programme.unit', { i: u.index })}: {u.title}</span>
								<span class="badge">{t('programme.rozkladHours', { n: hours.length || u.lessons })}</span>
							</span>
						</summary>
						{#if hours.length}
							<!-- Phase 22 (C3): one line per topic with its lesson numbers ("1-3.") and hours, as
							     the simple rozkład export prints it. -->
							<ul class="topics">
								{#each topicsOf(hours) as topic (topic[0].id)}
									<li>
										<span class="n">{seqRange(topic)}.</span>
										<span>
											{topic[0].topic}
											{#if topic.length > 1}<span class="muted">({t('plan.topicHours', { n: topic.length })})</span>{/if}
										</span>
									</li>
								{/each}
							</ul>
						{/if}
					</details>
				</li>
			{/each}
		</ul>
		<p><strong>{t('programme.rozkladTotal', { n: total })}</strong></p>
	{/if}
	<ClassFiles {classId} {owner} {hasPlan} {onimported} {onfail} />
</section>

<style>
	h2 { margin-top: 0; }
	.units { list-style: none; margin: 0 0 0.6rem; padding: 0; display: grid; gap: 0.35rem; }
	summary { cursor: pointer; }
	.row { display: inline-flex; gap: 0.5rem; justify-content: space-between; align-items: baseline; flex-wrap: wrap; width: calc(100% - 1.25rem); overflow-wrap: anywhere; }
	.topics { list-style: none; margin: 0.35rem 0 0.4rem; padding-left: 0.9rem; display: grid; gap: 0.15rem; }
	.topics li { display: flex; gap: 0.45rem; }
	.n { min-width: 2.6rem; text-align: right; color: var(--muted); font-variant-numeric: tabular-nums; }
	p { margin: 0.4rem 0; }
</style>
