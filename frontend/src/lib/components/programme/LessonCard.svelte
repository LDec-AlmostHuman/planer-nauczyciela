<script lang="ts">
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { features } from '#lib/features.svelte.ts';
	import { to } from '#lib/paths.ts';
	import { openLessonStudio, studioStore } from '#lib/plan-studio.svelte.ts';
	import { topicState, type LessonDesign, type TopicState } from '#lib/plan-topics.ts';
	import ReadingCover from '#lib/components/readings/ReadingCover.svelte';
	import { fmtDate, t, type TKey } from '#lib/i18n/translations.ts';
	import { curriculumStore } from '#lib/curriculum.svelte.ts';
	import { findListReading, readingText } from '#lib/podstawa-readings.ts';
	import { findReading } from '#lib/readings.svelte.ts';
	import type { Lesson } from '#lib/types.ts';
	import { lessonAnchor, needsStatus, planAction, planStore, todayIso } from '#lib/plan.svelte.ts';
	import LessonActions from '../plan/LessonActions.svelte';
	import LessonStatus from '../plan/LessonStatus.svelte';
	import ReqChips from '../plan/ReqChips.svelte';
	import LessonEditor from './LessonEditor.svelte';

	let {
		lesson,
		hour,
		of,
		joinable = false,
		design = null,
		onsaved,
		onfail
	}: {
		lesson: Lesson;
		/** Phase 22 (C3): the hour within a topic of several hours (its card shows the topic). */
		hour?: number;
		of?: number;
		/** Phase 22 (C3): the lesson may join the topic before it. */
		joinable?: boolean;
		/** Phase 22 (C5): the topic's studio design ("Gotowa" with its pack, else "Do przygotowania"). */
		design?: LessonDesign | null;
		onsaved: (l: Lesson) => void;
		onfail: (e: unknown) => void;
	} = $props();

	let editing = $state(false);
	const reading = $derived(findReading(lesson.reading));
	// Phase 25 B3: the lesson's reading on the class's podstawa lists - its text when it is no
	// catalogue reading, and whether the act makes it obligatory.
	const listed = $derived(findListReading(curriculumStore.doc?.readings, lesson.reading));

	let opening = $state(false);

	// Phase 10: past lessons still marked as planned wait for the teacher; review form shortcut.
	// Phase 16 (the pilot teacher): statuses, dates and moves only with plan tracking (the planning module).
	const tracking = $derived(features.plan_tracking);
	// Phase 22 (D3): "Udostępniona" only with the pupils' module (Phase 23).
	const status = $derived(topicState(design, features.pupil_module));
	const STATE_LABEL: Record<TopicState, TKey> = { todo: 'plan.topicTodo', ready: 'plan.topicReady', shared: 'plan.topicPupils' };
	const late = $derived(tracking && needsStatus(lesson, todayIso()));
	const noReserve = $derived(!!planStore.plan && planStore.plan.free === 0);
	let actionForm = $state<'postpone' | 'repeat' | null>(null);

	/** Open the planned lesson in the lesson studio (a design prefilled from the lesson). */
	async function toStudio(): Promise<boolean> {
		opening = true;
		try {
			await openLessonStudio(lesson.id);
			return true;
		} catch (e) {
			onfail(e);
			return false;
		} finally {
			opening = false;
		}
	}

	// Phase 22 (B7): the studio starts with a proposal - with a paid API key the button first opens
	// a row with the tick (a tick in every lesson's header would crowd the plan).
	const cost = new CostGate();
	let costAsk = $state(false);
	const openStudio = () => (cost.who ? (costAsk = !costAsk) : toStudio());

	function saved(l: Lesson) {
		editing = false;
		onsaved(l);
	}

	// Phase 22 (C3): join the topic before ("Połącz z poprzednią") or split this hour off.
	let joining = $state(false);
	async function setCont(cont: boolean) {
		joining = true;
		await planAction('PUT', `/api/lessons/${lesson.id}/cont`, { cont }, onfail);
		joining = false;
	}
</script>

<article class="card" id={lessonAnchor(lesson.seq)}>
	<header>
		<strong>{t('programme.lessonNo', { n: lesson.seq })}</strong>
		{#if hour && of}<span class="badge">{t('plan.hourOf', { i: hour, n: of })}</span>{/if}
		{#if tracking && lesson.date}<span class="muted">{fmtDate(lesson.date)}</span>{/if}
		{#if lesson.added}
			<span class="badge">{t('plan.added')}</span>
		{/if}
		{#if late}
			<span class="badge warn" title={t('plan.needsStatusHint')}>{t('plan.needsStatus')}</span>
		{/if}
		{#if lesson.ai_generated && !lesson.edited}
			<span class="badge">{t('programme.aiMarker')}</span>
		{/if}
		{#if !editing}
			<!-- Phase 22 (C3): the studio prepares one pack per topic, from its first hour.
			     Phase 22 (C5, the pilot teacher's prototype): its status, and "Pakiet lekcji" once it is ready.
			     Phase 23 (2026-12-11, the user's yes): the status shows in the static demo too. -->
			{#if !lesson.cont && studioStore.loaded}
				<span class="badge {status}">{t(STATE_LABEL[status])}</span>
			{/if}
			{#if !STATIC_DEMO && !lesson.cont && design?.ready}
				<a class="btn secondary" href={to(`/studio/${design.design_id}#studio-final`)}>{t('plan.topicPack')}</a>
			{:else if !STATIC_DEMO && !lesson.cont}
				<button
					type="button"
					class="btn secondary"
					onclick={openStudio}
					disabled={opening}
					aria-expanded={cost.who ? costAsk : undefined}
				>
					{t('studio.fromLesson')}
				</button>
			{/if}
			<button type="button" class="btn secondary" onclick={() => (editing = true)}>{t('programme.edit')}</button>
		{/if}
	</header>
	{#if costAsk && cost.who && !editing}
		<div class="cost-row">
			<CostConfirm gate={cost} disabled={opening} />
			<button type="button" class="btn" onclick={() => cost.go(toStudio)} disabled={opening || !cost.ok}>
				{t('studio.fromLesson')}
			</button>
		</div>
	{/if}
	{#if editing}
		<LessonEditor {lesson} hours={of ?? 1} onsave={saved} oncancel={() => (editing = false)} {onfail} />
	{:else}
		{#if tracking}<LessonStatus {lesson} {onfail} />{/if}
		{#if late}
			<p class="muted">{t('plan.needsStatusHint')}</p>
		{/if}
		{#if tracking && !STATIC_DEMO && lesson.status === 'revisit' && !actionForm}
			<button
				type="button"
				class="btn secondary revisit"
				onclick={() => (actionForm = 'repeat')}
				disabled={noReserve}
				title={noReserve ? t('plan.noReserveHint') : undefined}
			>
				{t('plan.repeat')}
			</button>
		{/if}
		<div class="topic">
			{#if reading}
				<ReadingCover {reading} size="small" />
			{/if}
			<div>
				{#if !hour}<p><strong>{lesson.topic}</strong></p>{/if}
				{#if reading}
					<p class="muted">
						{t('readings.lessonReading', { title: reading.title, author: reading.author })}
						{#if listed?.group.obligatory}<span class="badge" title={t('readings.obligatoryHint')}>{t('readings.obligatory')}</span>{/if}
					</p>
				{:else if listed}
					<p class="muted">
						{t('readings.listReading', { text: readingText(listed.item.text) })}
						{#if listed.group.obligatory}<span class="badge" title={t('readings.obligatoryHint')}>{t('readings.obligatory')}</span>{/if}
					</p>
				{/if}
			</div>
		</div>
		<ReqChips reqs={lesson.requirements ?? []} />
		{#if lesson.objectives.length}
			<p class="muted">{t('programme.objectives')}</p>
			<ul>
				{#each lesson.objectives as o, i (i)}
					<li>{o}</li>
				{/each}
			</ul>
		{/if}
		{#if lesson.activities}
			<p class="muted">{t('programme.activities')}</p>
			<p class="text">{lesson.activities}</p>
		{/if}
		{#if lesson.culture_refs?.length}
			<p class="muted">{t('programme.cultureRefs')}</p>
			<ul>
				{#each lesson.culture_refs as r, i (i)}<li>{r}</li>{/each}
			</ul>
		{/if}
		{#if lesson.homework}
			<p class="muted">{t('programme.homework')}</p>
			<p>{lesson.homework}</p>
		{/if}
		{#if !STATIC_DEMO && (joinable || lesson.cont)}
			<div class="block-row">
				{#if lesson.cont}
					<button type="button" class="btn secondary" title={t('plan.splitTopicHint')} onclick={() => setCont(false)} disabled={joining}>
						{t('plan.splitTopic')}
					</button>
				{:else}
					<button type="button" class="btn secondary" title={t('plan.joinPrevHint')} onclick={() => setCont(true)} disabled={joining}>
						{t('plan.joinPrev')}
					</button>
				{/if}
			</div>
		{/if}
		{#if tracking && !STATIC_DEMO}
			<LessonActions {lesson} bind:form={actionForm} {onfail} />
		{/if}
	{/if}
</article>

<style>
	article { padding: 0.9rem 1rem; }
	header { display: flex; gap: 0.6rem; align-items: center; flex-wrap: wrap; margin-bottom: 0.4rem; }
	header .btn { margin-left: auto; padding: 0.25rem 0.75rem; }
	header .btn + .btn { margin-left: 0; }
	/* Phase 22 (C5): the topic's studio status. */
	.badge.ready { background: var(--accent); color: var(--accent-text); }
	.badge.shared { background: var(--accent-soft); color: var(--accent); box-shadow: inset 0 0 0 1px var(--accent); }
	.badge.todo { background: transparent; box-shadow: inset 0 0 0 1px var(--border); color: var(--muted); }
	p { margin: 0 0 0.35rem; }
	.cost-row { display: flex; gap: 0.6rem 0.75rem; flex-wrap: wrap; align-items: center; margin: 0 0 0.6rem; }
	.topic { display: flex; gap: 0.75rem; align-items: flex-start; margin-bottom: 0.35rem; }
	ul { margin: 0 0 0.5rem; padding-left: 1.25rem; }
	.text { white-space: pre-line; }
	.revisit { padding: 0.25rem 0.75rem; margin-bottom: 0.4rem; }
	.block-row { margin: 0.2rem 0 0.4rem; }
	.block-row .btn { padding: 0.2rem 0.7rem; font-size: 0.85rem; }
</style>
