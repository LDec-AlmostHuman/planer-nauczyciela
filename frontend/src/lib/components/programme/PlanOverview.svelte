<script lang="ts">
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { features } from '#lib/features.svelte.ts';
	import type { Programme } from '#lib/types.ts';
	import RozkladCard from '../rozklad/RozkladCard.svelte';
	import ExportPanel from './ExportPanel.svelte';
	import YearGantt from './YearGantt.svelte';

	/**
	 * Top of the class plan: the Gantt chart with plan tracking, otherwise (Phase 16, the pilot teacher) the
	 * rozkład materiału with topics, hours and the teacher's own file; then the downloads.
	 */
	let {
		programme,
		loaded,
		ready,
		hasMaterials,
		classId,
		owner,
		zjazd,
		onimported,
		onfail
	}: {
		programme: Programme | null;
		loaded: boolean;
		/** Lessons are ready and nothing is generating (downloads offered). */
		ready: boolean;
		hasMaterials: boolean;
		classId: string;
		owner: boolean;
		zjazd: boolean;
		/** Phase 17: a plan was created from the teacher's own rozkład. */
		onimported: () => void;
		onfail: (e: unknown) => void;
	} = $props();
</script>

<!-- Phase 22 (C2): a plan without dates (no timetable) has no weeks to draw - the rozkład card. -->
{#if features.plan_tracking && programme?.dated !== false}
	{#if programme?.outline && programme.status !== 'draft'}
		<YearGantt outline={programme.outline} {zjazd} />
	{/if}
{:else if loaded}
	<RozkladCard
		outline={programme?.status === 'draft' ? null : (programme?.outline ?? null)}
		{classId}
		{owner}
		hasPlan={!!programme}
		{onimported}
		{onfail}
	/>
{/if}
{#if programme && ready && !STATIC_DEMO}
	<ExportPanel programmeId={programme.id} {hasMaterials} />
{/if}
