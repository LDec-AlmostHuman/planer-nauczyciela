<script lang="ts">
	import { to } from '#lib/paths.ts';
	import { onMount, untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import { api, ApiError } from '#lib/api.ts';
	import { cat } from '#lib/catalog.ts';
	import { cleanClass, emptyWeekly, missingFields } from '#lib/classes.ts';
	import LockedNotice from '#lib/components/LockedNotice.svelte';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { session } from '#lib/session.svelte.ts';
	import type { ClassProfile } from '#lib/studio-types.ts';
	import type { CalendarDefaults, ClassData, ClassInput, ClassSummary, Reference } from '#lib/types.ts';
	import BreaksEditor from './BreaksEditor.svelte';
	import CalendarForm from './CalendarForm.svelte';
	import ClassMainFields from './ClassMainFields.svelte';
	import ClassMoreFields from './ClassMoreFields.svelte';
	import SchedulePreview from './SchedulePreview.svelte';

	/** `classId` is set when editing an existing class; absent for a new one. Phase 21 (the pilot teacher's
	 * five fields): the lesson length is kept in the class's studio `profile`; everything else
	 * than the five fields - name, timetable, voivodeship and breaks - is under "Więcej o klasie". */
	let { initial, classId, profile }: { initial: ClassInput; classId?: string; profile?: ClassProfile | null } = $props();

	// The editor owns a private copy; later changes to `initial` are intentionally ignored.
	let form = $state<ClassInput>(untrack(() => $state.snapshot(initial) as ClassInput));
	let reference = $state<Reference | null>(null);
	let locked = $state(false);
	let busy = $state(false);
	let error = $state('');
	let defaultsError = $state('');
	let lastDefaults = '';
	/** Earlier classes: their profiles and subject names are offered as suggestions. */
	let known = $state<ClassSummary[]>([]);
	/** Phase 24 E: the schools of earlier classes. */
	const schools = $derived([...new Set(known.map((c) => c.school_name).filter((s): s is string => !!s))]);
	const startMinutes = untrack(() => profile?.lesson_minutes ?? 45);
	let minutes = $state(startMinutes);
	/** The podstawa subject was chosen by hand (an existing class keeps its own). */
	let picked = $state(untrack(() => !!classId));
	let more = $state(false);

	// Phase 21: the voivodeship only adds the winter holidays - the school year is enough.
	const canDefaults = $derived(!!form.school_year);

	onMount(async () => {
		api<ClassSummary[]>('GET', '/api/classes')
			.then((list) => (known = list))
			.catch(() => {});
		try {
			reference = await api<Reference>('GET', '/api/reference');
			if (!form.school_year && reference.school_years.length) form.school_year = reference.school_years[0].id;
		} catch (e) {
			error = errorText(e);
		}
	});

	// Zaoczna classes meet in zjazdy; every other form of study follows a weekly pattern.
	$effect(() => {
		const zjazd = form.study_form === 'zaoczna';
		const type = untrack(() => form.calendar.pattern.type);
		if (zjazd && type !== 'zjazd') form.calendar.pattern = { type: 'zjazd', sessions: [] };
		if (!zjazd && type !== 'weekly') form.calendar.pattern = { type: 'weekly', per_weekday: emptyWeekly() };
	});

	// New class: load the school year dates and breaks as soon as year and voivodeship are known.
	$effect(() => {
		if (classId || !form.school_year) return;
		const key = [form.school_year, form.voivodeship, form.cohort, form.graduating].join('|');
		if (key === lastDefaults) return;
		lastDefaults = key;
		untrack(loadDefaults);
	});

	async function loadDefaults() {
		defaultsError = '';
		const { school_year, voivodeship, cohort, graduating } = form;
		// Phase 21: without a voivodeship the dates and breaks load, the winter holidays do not.
		try {
			const d = await api<CalendarDefaults>('POST', '/api/calendar/defaults', { school_year, voivodeship, cohort, graduating });
			form.calendar.start = d.start;
			form.calendar.end = d.end;
			form.calendar.breaks = d.breaks;
		} catch (e) {
			if (e instanceof ApiError && e.status === 423) locked = true;
			else defaultsError = errorText(e);
		}
	}

	/** The lesson length goes into the class's studio profile, the rest of which stays as it is. */
	async function saveLength(id: string) {
		const base: ClassProfile = profile ?? { students_count: null, lesson_minutes: null, equipment: [], needs_note: null };
		await api<ClassProfile>('PUT', `/api/classes/${id}/profile`, { ...base, lesson_minutes: minutes });
	}

	/** A field's label as the teacher sees it, without the example in brackets. */
	const label = (k: Parameters<typeof t>[0]) => t(k).replace(/\s*\(.*\)\s*$/, '');

	async function save(e: SubmitEvent) {
		e.preventDefault();
		error = '';
		// Phase 20 (the pilot teacher): name the empty fields instead of the server's generic error.
		const missing = missingFields(form);
		if (missing.length) {
			error = t('classes.errMissing', { fields: missing.map(label).join(', ') });
			// The school year and the dates sit under "Więcej o klasie".
			if (missing.some((k) => k.startsWith('calendar.') || k === 'classes.schoolYear')) more = true;
			return;
		}
		if (!(minutes >= 10 && minutes <= 180)) {
			error = t('classes.errLessonLength');
			return;
		}
		busy = true;
		try {
			const body = cleanClass(form);
			const c = classId
				? await api<ClassData>('PUT', `/api/classes/${classId}`, body)
				: await api<ClassData>('POST', '/api/classes', body);
			if (!classId || minutes !== startMinutes) await saveLength(c.id);
			await goto(to(`/classes/${c.id}`));
		} catch (err) {
			if (err instanceof ApiError && err.status === 423) locked = true;
			else error = errorText(err);
		} finally {
			busy = false;
		}
	}
</script>

{#if locked && session.me?.licence}
	<LockedNotice licence={session.me.licence} isAdmin={session.me.user.role === 'school_admin'} />
{:else}
	<!-- Phase 21: the folded "Więcej o klasie" may hide fields the browser cannot point to, so
	     `missingFields` names what is missing instead (and opens the section when needed). -->
	<form class="stack" onsubmit={save} novalidate>
		<section class="card">
			<h2>{t('classes.infoTitle')}</h2>
			<ClassMainFields bind:data={form} bind:minutes {picked} {reference} {known} />
		</section>
		<!-- Phase 21: the cards below were always open before; now optional and folded. -->
		<details class="more" bind:open={more}>
			<summary>{t('classes.more')}</summary>
			<section class="card">
				<h2>{t('classes.moreTitle')}</h2>
				<ClassMoreFields bind:data={form} bind:picked {reference} {schools} />
			</section>
			<section class="card">
				<h2>{t('calendar.title')}</h2>
				<div class="defaults">
					<button type="button" class="btn secondary" onclick={loadDefaults} disabled={!canDefaults}>
						{t('calendar.loadDefaults')}
					</button>
					{#if !canDefaults}<span class="muted">{t('calendar.defaultsHint')}</span>{/if}
				</div>
				{#if defaultsError}<div class="notice error">{defaultsError}</div>{/if}
				<CalendarForm bind:calendar={form.calendar} />
			</section>
			<section class="card">
				<h2>{t('calendar.breaksTitle')}</h2>
				<!-- Phase 20 (the pilot teacher): the voivodeship only decides the winter holidays - it sits with the breaks. -->
				<div class="field voiv">
					<label for="c-voiv">{t('classes.voivodeship')}</label>
					<select id="c-voiv" bind:value={form.voivodeship}>
						<option value="">{t('classes.voivodeshipNone')}</option>
						{#each reference?.voivodeships ?? [] as code (code)}<option value={code}>{cat('vv', code)}</option>{/each}
					</select>
					<span class="muted">{t('classes.voivodeshipHint')}</span>
				</div>
				<BreaksEditor bind:breaks={form.calendar.breaks} />
			</section>
			<section class="card">
				<SchedulePreview calendar={form.calendar} />
			</section>
		</details>
		{#if error}<div class="notice error">{error}</div>{/if}
		<div class="actions">
			<button class="btn" disabled={busy}>{t('classes.save')}</button>
			<a class="btn secondary" href={classId ? `/classes/${classId}` : '/'}>{t('common.cancel')}</a>
		</div>
		<!-- Phase 20 (the pilot teacher): a way back to the class list at the end of the form. -->
		<a class="back" href={to('/klasy')}>{t('classes.backToList')}</a>
	</form>
{/if}

<style>
	.defaults { display: flex; flex-wrap: wrap; gap: 0.5rem 1rem; align-items: center; margin-bottom: 0.9rem; }
	.actions { display: flex; gap: 0.75rem; }
	.voiv { max-width: 320px; margin-bottom: 0.9rem; }
	.voiv .muted { font-size: 0.85rem; }
	.back { align-self: flex-start; }
	.more > summary { cursor: pointer; font-weight: 550; padding: 0.25rem 0; }
	.more > section { margin-top: 1rem; }
</style>
