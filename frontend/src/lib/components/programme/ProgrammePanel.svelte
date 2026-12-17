<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { api, ApiError } from '#lib/api.ts';
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { failedUnits, isGenerating } from '#lib/programme.ts';
	import type { Programme, ScopeRequest } from '#lib/types.ts';
	import { UnitMaterials } from '#lib/unit-materials.svelte.ts';
	import MaterialsPanel from '../materials/MaterialsPanel.svelte';
	import { onReflow } from '#lib/plan.svelte.ts';
	import RequirementMap from '../plan/RequirementMap.svelte';
	import GenerationProgress from './GenerationProgress.svelte';
	import LessonsView from './LessonsView.svelte';
	import NextStep from './NextStep.svelte';
	import PlanChat from './PlanChat.svelte';
	import RequirementsDropped from './RequirementsDropped.svelte';
	import { planWaiting } from '#lib/plan-chat.ts';
	import OutlineEditor from './OutlineEditor.svelte';
	import PlanOverview from './PlanOverview.svelte';
	import PlanStart from './PlanStart.svelte';

	/** `onlocked` is called when the licence lock (423) is hit, so the page shows LockedNotice. */
	let {
		classId,
		zjazd,
		slots,
		owner,
		onlocked
	}: {
		classId: string;
		zjazd: boolean;
		/** Calendar lessons (reserve limit). */
		slots: number;
		/** The class's own teacher (may attach the rozkład file). */
		owner: boolean;
		onlocked: () => void;
	} = $props();

	let programme = $state<Programme | null>(null);
	let loaded = $state(false);
	let busy = $state(false);
	let error = $state('');

	const generating = $derived(isGenerating(programme));
	const failed = $derived(programme ? failedUnits(programme.jobs) : []);
	// Phase 25 B6: działy whose requirements could not be matched (the offer is back for them).
	const failedRequirements = $derived(programme ? failedUnits(programme.jobs, 'requirements') : []);

	// Unit materials (Phase 05): loaded once lessons are ready and again whenever a run finishes.
	const materials = new UnitMaterials((e) => fail(e));
	const lessonsReady = $derived(programme?.status === 'lessons_ready' && !generating);
	const programmeId = $derived(programme?.id ?? '');
	const hasMaterials = $derived(!!materials.items?.length);
	// Phase 22 (B5): jobs waiting for the teacher's own ChatGPT or Claude chat.
	const chatWaiting = $derived(planWaiting(programme));
	const canSwitch = $derived(!!programme && !programme.via_chat && programme.jobs.some((j) => j.status === 'queued'));

	function fail(e: unknown) {
		if (e instanceof ApiError && e.status === 423) onlocked();
		else error = errorText(e);
	}

	async function load() {
		try {
			programme = await api<Programme | null>('GET', `/api/classes/${classId}/programme`);
			loaded = true;
		} catch (e) {
			fail(e);
		}
	}

	onMount(load);

	// Re-runs only when `lessonsReady` or the programme id change, not on every poll.
	// Cleared while a run is busy, so no stale downloads are offered before the reload.
	$effect(() => {
		if (!lessonsReady || !programmeId) {
			materials.items = null;
			return;
		}
		const id = programmeId;
		untrack(() => materials.load(id));
	});

	// Phase 10: postponing, reviews and restored slots move lessons, so the server recomputes the
	// unit ranges - reload the programme (Gantt, unit headers) after each of them.
	onReflow(load);

	// Poll every 2 s while jobs wait or run; the cleanup stops it when done or on destroy.
	$effect(() => {
		if (!generating) return;
		const timer = setInterval(load, 2000);
		return () => clearInterval(timer);
	});

	/** Run an action returning the updated programme; returns false on failure. */
	async function run(method: string, path: string, body?: unknown): Promise<boolean> {
		busy = true;
		error = '';
		try {
			programme = await api<Programme>(method, path, body);
			return true;
		} catch (e) {
			fail(e);
			return false;
		} finally {
			busy = false;
		}
	}

	// Phase 22 (C2): `hours` for a class without a timetable.
	const create = (prompt: string, reserve: number, hours?: number) =>
		run('POST', `/api/classes/${classId}/programme`, hours ? { prompt, reserve, hours } : { prompt, reserve });
	// Phase 21: "Utwórz nowy rozkład" - semester, hours, scope and assumptions.
	const createScope = (body: ScopeRequest) => run('POST', `/api/classes/${classId}/programme`, body);

	/** `false` when nothing was started (cancelled or refused) - the cost tick then stays. */
	async function regenerate(
		confirmKey: 'programme.confirmRegenerate' | 'programme.confirmRegenerateLessons'
	): Promise<boolean> {
		if (!programme || !confirm(t(confirmKey))) return false;
		return run('POST', `/api/programmes/${programme.id}/regenerate-outline`);
	}
	// Phase 22 (B7): the "Wygeneruj ponownie" shown while a plan is unfinished - after the tick.
	const cost = new CostGate();

	// Phase 17: a plan from the teacher's own rozkład remounts the lessons; the AI fill keeps topics.
	let importRev = $state(0);
	const imported = () => ((importRev += 1), load());
	const fill = async () => !!programme && run('POST', `/api/programmes/${programme.id}/fill`);

	/** Queue one unit again; edited lessons are kept. The returned jobs start the polling.
	 * Confirmed in the page by LessonsView (Phase 16). */
	async function regenerateUnit(index: number): Promise<boolean> {
		if (!programme) return false;
		return run('POST', `/api/programmes/${programme.id}/units/${index}/regenerate`);
	}
</script>

<!-- Phase 22 (C5, the pilot teacher's prototype): the class home starts with the next topic to prepare. -->
{#if owner && lessonsReady && programme}
	<NextStep {programme} onfail={fail} />
{/if}
<PlanOverview {programme} {loaded} ready={lessonsReady} {hasMaterials} {classId} {owner} {zjazd} onimported={imported} onfail={fail} />

<section class="card">
	<h2>{t('programme.title')}</h2>
	{#if error}
		<div class="notice error">{error}</div>
	{/if}
	{#if !loaded}
		<p class="muted">{t('common.loading')}</p>
	{:else if !programme}
		<PlanStart {classId} {busy} {slots} oncreate={create} oncreatescope={createScope} onfail={fail} />
	{:else if chatWaiting.length}
		{#if generating}<GenerationProgress jobs={programme.jobs} units={programme.outline?.units ?? []} />{/if}
		<PlanChat {programme} {busy} {run} onpasted={load} />
	{:else if generating}
		<GenerationProgress jobs={programme.jobs} units={programme.outline?.units ?? []} />
		{#if canSwitch}
			<!-- Phase 22 (B5): what the assistant has not started yet, in the teacher's own chat. -->
			<div class="switch">
				<small class="muted">{t('programme.chatSwitchHint')}</small>
				<button
					type="button"
					class="btn secondary"
					onclick={() => run('POST', `/api/programmes/${programme?.id}/chat/mode`, { chat: true })}
					disabled={busy}
				>
					{t('programme.chatSwitch')}
				</button>
			</div>
		{/if}
	{:else if programme.status === 'outline_ready' && programme.outline}
		{#key programme.updated_at}
			<OutlineEditor
				{programme}
				{busy}
				{run}
				onregenerate={() => regenerate('programme.confirmRegenerate')}
			/>
		{/key}
	{:else if programme.status === 'lessons_ready'}
		{#if failed.length}
			<div class="notice error">{t('programme.unitRegenFailed', { units: failed.join(', ') })}</div>
		{/if}
		<!-- Phase 25 B6: a plan moved onto the new podstawa - its lessons lost their requirements. -->
		{#if owner && programme.requirements_dropped}
			<RequirementsDropped programmeId={programme.id} failed={failedRequirements} {busy} {run} />
		{/if}
		{#key importRev}
			<LessonsView
				{programme}
				{zjazd}
				onfail={fail}
				{busy}
				onregenerate={() => regenerate('programme.confirmRegenerateLessons')}
				onregenerateunit={regenerateUnit}
				onfill={fill}
			/>
		{/key}
	{:else}
		<GenerationProgress jobs={programme.jobs} units={programme.outline?.units ?? []} />
		{#if programme.status === 'draft'}
			<PlanStart {classId} {busy} {slots} {programme} oncreate={create} oncreatescope={createScope} onfail={fail} />
		{:else}
			<div class="again">
				<CostConfirm gate={cost} disabled={busy} />
				<button
					type="button"
					class="btn secondary"
					disabled={busy || !cost.ok}
					onclick={() => cost.go(() => regenerate('programme.confirmRegenerateLessons'))}
				>
					{t('programme.regenerate')}
				</button>
			</div>
		{/if}
	{/if}
</section>

{#if lessonsReady && programme}
	<RequirementMap programmeId={programme.id} onfail={fail} />
{/if}

{#if programme?.status === 'lessons_ready'}
	<MaterialsPanel
		{programme}
		items={materials.items}
		{generating}
		onprogramme={(p) => (programme = p)}
		onsaved={(m) => materials.replace(m)}
		onfail={fail}
	/>
{/if}

<style>
	.again { display: flex; gap: 0.6rem 0.75rem; flex-wrap: wrap; align-items: center; }
	.switch { display: flex; gap: 0.6rem 0.75rem; flex-wrap: wrap; align-items: center; margin-top: 0.75rem; }
</style>
