<script lang="ts">
	import { onMount } from 'svelte';
	import { api } from '#lib/api.ts';
	import { apiHref, STATIC_DEMO } from '#lib/demo.ts';
	import { fmtNum, gLabel } from '#lib/grading.ts';
	import type { GradesSummary, ParticipationItem } from '#lib/grading-types.ts';
	import { t } from '#lib/i18n/translations.ts';

	/**
	 * "Podsumowanie": per student the weighted knowledge average over entries with a value (missing
	 * data shown as a count, never as 0) and participation listed separately, never averaged in.
	 */
	let { classId, onfail }: { classId: string; onfail: (e: unknown) => void } = $props();

	let data = $state<GradesSummary | null>(null);
	const levels = $derived(new Map((data?.assessments ?? []).map((a) => [a.id, a.levels ?? []])));

	onMount(async () => {
		try {
			data = await api<GradesSummary>('GET', `/api/classes/${classId}/grades`);
		} catch (e) {
			data = { students: [], assessments: [] };
			onfail(e);
		}
	});

	/** Participation result: the grade, the level (with its text), or the state. */
	function shown(p: ParticipationItem): string {
		if (p.state !== 'value') return gLabel('state', p.state);
		if (p.grade) return p.grade;
		if (p.level != null) {
			const text = levels.get(p.assessment_id)?.[p.level - 1];
			return text ? `${p.level}. ${text}` : String(p.level);
		}
		return t('grading.resultNone');
	}
</script>

<p class="muted">{t('grading.sumLead')}</p>
{#if !STATIC_DEMO}
	<p><a class="btn secondary" href={apiHref(`/api/classes/${classId}/grades.csv`)} download>{t('grading.csv')}</a></p>
{/if}
{#if !data}
	<p class="muted">{t('common.loading')}</p>
{:else if !data.students.length}
	<p class="muted">{t('grading.sumEmpty')}</p>
{:else}
	<ul class="list">
		{#each data.students as s (s.id)}
			<li>
				<div class="who">
					<strong>{s.name}</strong>
					<span>
						<span class="muted">{t('grading.sumAverage')}:</span>
						<strong>{s.knowledge.average != null ? fmtNum(s.knowledge.average, 2) : t('grading.sumNoData')}</strong>
					</span>
					<span class="muted">{t('grading.sumCounts', { graded: s.knowledge.graded, missing: s.knowledge.missing })}</span>
				</div>
				<div class="part">
					<span class="muted">{t('grading.sumParticipation')}</span>
					{#if s.participation.length}
						<ul>
							{#each s.participation as p (p.assessment_id)}
								<li>{p.title}: {shown(p)}</li>
							{/each}
						</ul>
					{:else}
						<span class="muted">{t('grading.sumParticipationNone')}</span>
					{/if}
				</div>
			</li>
		{/each}
	</ul>
{/if}

<style>
	.who, .part { display: grid; gap: 0.15rem; min-width: 0; overflow-wrap: anywhere; }
	.who { flex: 1 1 16rem; }
	.part { flex: 1 1 16rem; }
	.part ul { margin: 0; padding-left: 1.1rem; }
	/* Nested items: plain bullets, not the rows of the global .list. */
	.part li { display: list-item; padding: 0; border: none; }
</style>
