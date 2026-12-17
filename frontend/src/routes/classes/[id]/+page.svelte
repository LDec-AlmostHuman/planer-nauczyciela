<script lang="ts">
	import { to } from '#lib/paths.ts';
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { api, ApiError } from '#lib/api.ts';
	import ClassDetails from '#lib/components/class/ClassDetails.svelte';
	import ClassYearNotice from '#lib/components/class/ClassYearNotice.svelte';
	import NextYearPanel from '#lib/components/class/NextYearPanel.svelte';
	import ClassProfileCard from '#lib/components/class/ClassProfileCard.svelte';
	import DzialyCard from '#lib/components/class/DzialyCard.svelte';
	import DemoRoster from '#lib/components/class/DemoRoster.svelte';
	import PupilsCard from '#lib/components/class/PupilsCard.svelte';
	import SeatsCard from '#lib/components/class/SeatsCard.svelte';
	import NeedsCard from '#lib/components/class/NeedsCard.svelte';
	import HomeworkCard from '#lib/components/homework/HomeworkCard.svelte';
	import PupilDataCard from '#lib/components/homework/PupilDataCard.svelte';
	import RosterCard from '#lib/components/class/RosterCard.svelte';
	import ScheduleView from '#lib/components/class/ScheduleView.svelte';
	import LockedNotice from '#lib/components/LockedNotice.svelte';
	import ProgrammePanel from '#lib/components/programme/ProgrammePanel.svelte';
	import { subjectOf } from '#lib/catalog.ts';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { loadCurriculum } from '#lib/curriculum.svelte.ts';
	import { errorText } from '#lib/errors.ts';
	import { features, loadFeatures } from '#lib/features.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { session } from '#lib/session.svelte.ts';
	import type { ClassData, Schedule } from '#lib/types.ts';

	const id = $derived(page.params.id ?? '');
	let data = $state<ClassData | null>(null);
	let schedule = $state<Schedule | null>(null);
	let locked = $state(false);
	// Phase 23 Stage 2 (H6): bumped when the pupils' data is deleted - the seats and homework cards reload.
	let pupilData = $state(0);
	// Phase 23 Stage 3: bumped when register numbers are added or removed - "Potrzeby uczniów" reloads.
	let seatsChanged = $state(0);
	let error = $state('');
	let busy = $state(false);
	/** Phase 12 (CR-01): students on the roster; the old demo roster card hides once there are any. */
	let rosterCount = $state(0);
	/** Phase 24 D: "Przenieś na nowy rok szkolny" opened. */
	let moving = $state(false);
	// The roster and grading belong to the class's own teacher only (school admins do not see them).
	const isOwner = $derived(!!data && session.me?.user.id === data.teacher_id);

	function fail(e: unknown) {
		if (e instanceof ApiError && e.status === 423) locked = true;
		else error = errorText(e);
	}

	onMount(async () => {
		loadFeatures();
		try {
			[data, schedule] = await Promise.all([
				api<ClassData>('GET', `/api/classes/${id}`),
				api<Schedule>('GET', `/api/classes/${id}/schedule`)
			]);
			// Phase 10: podstawa programowa of the class (requirement codes in the lesson editor).
			loadCurriculum(data.subject, data.school_type, {
				qualification: data.qualification,
				extended: data.studio_profile?.extended ?? false,
				version: data.curriculum_version,
				variant: data.variant,
				grade: data.grade,
				schoolYear: data.school_year
			});
		} catch (e) {
			fail(e);
		}
	});

	async function remove() {
		if (!data || !confirm(t('classes.confirmDelete', { name: data.name }))) return;
		busy = true;
		try {
			await api('DELETE', `/api/classes/${id}`);
			await goto(to('/klasy'));
		} catch (e) {
			fail(e);
		} finally {
			busy = false;
		}
	}
</script>

{#if locked && session.me?.licence}
	<LockedNotice licence={session.me.licence} isAdmin={session.me.user.role === 'school_admin'} />
{:else if error}
	<div class="notice error">{error}</div>
	<a href={to('/klasy')}>{t('classes.back')}</a>
{:else if data}
	<!-- Phase 24 D: the notice about the class's new version, or the archive. -->
	<ClassYearNotice {data} owner={isOwner} onchange={(c) => (data = c)} onremove={remove} onfail={fail} />
	<section class="card">
		<h1>{data.name} <span class="muted">{subjectOf(data)}</span></h1>
		<ClassDetails {data} />
		<div class="actions">
			<a class="btn" href={to(`/classes/${id}/edit`)}>{t('classes.edit')}</a>
			{#if features.grading && isOwner}
				<a class="btn secondary" href={to(`/classes/${id}/oceny`)}>{t('grading.classLink')}</a>
			{/if}
			<button type="button" class="btn secondary" onclick={remove} disabled={busy}>{t('classes.delete')}</button>
			<!-- Phase 24 D: once per class - a class with its copy shows the notice instead. -->
			{#if isOwner && !data.next_year && !STATIC_DEMO && !moving}
				<button type="button" class="btn secondary" onclick={() => (moving = true)}>{t('classes.nextYear')}</button>
			{/if}
		</div>
		<NextYearPanel {data} bind:open={moving} onfail={fail} />
	</section>
	{#key data.studio_profile}
		<ClassProfileCard classId={id} profile={data.studio_profile} onfail={fail} />
	{/key}
	<!-- Phase 25 B4: the działy of the podstawa this class covers this school year. -->
	{#key `${data.subject}|${data.studio_profile?.extended ?? false}`}
		<DzialyCard classId={id} owner={isOwner} />
	{/key}
	{#if features.roster && isOwner}
		<RosterCard
			classId={id}
			oncount={(n) => (rosterCount = n)}
			onprofile={(p) => {
				if (data) data.studio_profile = p;
			}}
		/>
	{/if}
	<!-- Phase 16 (the pilot teacher): no student list in the planner; the old demo names show only with the roster feature. -->
	{#if features.roster && data.demo_roster?.length && rosterCount === 0}
		<DemoRoster names={data.demo_roster} />
	{/if}
	<ProgrammePanel
		classId={id}
		zjazd={data.calendar.pattern.type === 'zjazd'}
		slots={schedule?.total_slots ?? 0}
		owner={isOwner}
		onlocked={() => (locked = true)}
	/>
	<!-- Phase 23 Stage 1: the class code pupils come in with, and the lessons shared with them. -->
	{#if features.pupil_module}
		<PupilsCard classId={id} owner={isOwner} />
	{/if}
	<!-- Phase 23 Stage 2: register numbers and PINs for homework (the class's own teacher). -->
	{#key pupilData}
		{#if features.homework && isOwner}
			<SeatsCard classId={id} className={data.name} onnumbers={() => seatsChanged++} />
			<!-- Phase 23 Stage 3 (A1): what helps each pupil learn, per register number. -->
			{#if features.adaptation}{#key seatsChanged}<NeedsCard classId={id} />{/key}{/if}
			<HomeworkCard classId={id} />
		{/if}
	{/key}
	<!-- Phase 23 Stage 2 (H6): the pupils' data held, deleted at any time (also with the flag off);
	     the cards above reload after it. -->
	{#if isOwner}<PupilDataCard classId={id} className={data.name} ondeleted={() => pupilData++} />{/if}
	<!-- Phase 16: the weekly timetable belongs to the planning module (plan tracking). -->
	{#if schedule && features.plan_tracking}
		<section class="card">
			<h2>{t('calendar.scheduleTitle')}</h2>
			<ScheduleView {schedule} zjazd={data.calendar.pattern.type === 'zjazd'} />
		</section>
	{/if}
{:else}
	<p class="muted">{t('common.loading')}</p>
{/if}

<style>
	.actions { display: flex; gap: 0.75rem; margin-top: 1rem; flex-wrap: wrap; }
</style>
