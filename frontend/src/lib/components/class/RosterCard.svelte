<script lang="ts">
	import { onMount } from 'svelte';
	import { api } from '#lib/api.ts';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { byName, emptyStudent, studentBody } from '#lib/roster.ts';
	import type { Student, StudentInput } from '#lib/roster-types.ts';
	import type { ClassProfile } from '#lib/studio-types.ts';
	import RosterProfile from './RosterProfile.svelte';
	import StudentForm from './StudentForm.svelte';
	import StudentRow from './StudentRow.svelte';

	/**
	 * Phase 12 (CR-01) "Uczniowie": the class teacher's student list with needs and support, "Usuń
	 * listę" and "Uzupełnij profil klasy" (anonymous counts only). Errors stay inside the card.
	 * COMPLIANCE-REVIEW: CR-01 - nothing here is ever sent to the AI assistant.
	 */
	let {
		classId,
		oncount,
		onprofile
	}: {
		classId: string;
		/** Number of students on the list (the page hides the old demo roster when it is > 0). */
		oncount: (n: number) => void;
		/** The class profile after "Uzupełnij profil klasy". */
		onprofile: (p: ClassProfile) => void;
	} = $props();

	let students = $state<Student[] | null>(null);
	/** 'new', a student id being edited, or null. */
	let editing = $state<string | null>(null);
	let profileOpen = $state(false);
	let busy = $state(false);
	let error = $state('');
	let applied = $state(false);
	const canEdit = !STATIC_DEMO;

	$effect(() => oncount(students?.length ?? 0));

	function fail(e: unknown) {
		error = errorText(e);
	}

	onMount(async () => {
		try {
			students = byName(await api<Student[]>('GET', `/api/classes/${classId}/students`));
		} catch (e) {
			students = [];
			fail(e);
		}
	});

	/** Run a change; on success clear the error and close the form. */
	async function change(work: () => Promise<void>) {
		busy = true;
		error = '';
		applied = false;
		try {
			await work();
			editing = null;
		} catch (e) {
			fail(e);
		} finally {
			busy = false;
		}
	}

	const save = (s: StudentInput) =>
		change(async () => {
			const body = studentBody(s);
			if (editing === 'new') {
				const created = await api<Student>('POST', `/api/classes/${classId}/students`, body);
				students = byName([...(students ?? []), created]);
			} else {
				const id = editing;
				const updated = await api<Student>('PUT', `/api/classes/${classId}/students/${id}`, body);
				students = byName((students ?? []).map((x) => (x.id === id ? updated : x)));
			}
		});

	function remove(s: Student) {
		if (!confirm(t('roster.confirmDelete', { name: s.name }))) return;
		change(async () => {
			await api('DELETE', `/api/classes/${classId}/students/${s.id}`);
			students = (students ?? []).filter((x) => x.id !== s.id);
		});
	}

	function removeAll() {
		if (!confirm(t('roster.confirmDeleteAll'))) return;
		change(async () => {
			await api('DELETE', `/api/classes/${classId}/students`);
			students = [];
			profileOpen = false;
		});
	}
</script>

<section class="card">
	<h2>{t('roster.title')}</h2>
	<p class="lead">{t('roster.lead')}</p>
	<p class="notice ok">{t('roster.privacy')}</p>
	{#if error}<p class="notice error">{error}</p>{/if}
	{#if applied}<p class="notice ok">{t('roster.profileApplied')}</p>{/if}
	{#if !students}
		<p class="muted">{t('common.loading')}</p>
	{:else}
		{#if students.length}
			<p class="muted">{t('roster.count', { n: students.length })}</p>
			<ul class="list">
				{#each students as s (s.id)}
					<li>
						{#if editing === s.id}
							<StudentForm initial={s} id="st-{s.id}" {busy} onsave={save} oncancel={() => (editing = null)} />
						{:else}
							<StudentRow
								student={s}
								actions={canEdit}
								disabled={busy || editing !== null}
								onedit={() => (editing = s.id)}
								ondelete={() => remove(s)}
							/>
						{/if}
					</li>
				{/each}
			</ul>
		{:else}
			<p class="muted">{t('roster.empty')}</p>
		{/if}
		{#if editing === 'new'}
			<StudentForm initial={emptyStudent()} id="st-new" {busy} onsave={save} oncancel={() => (editing = null)} />
		{/if}
		{#if profileOpen}
			<RosterProfile
				{classId}
				onapplied={(p) => {
					profileOpen = false;
					applied = true;
					onprofile(p);
				}}
				onclose={() => (profileOpen = false)}
				onfail={fail}
			/>
		{/if}
		<div class="actions">
			{#if canEdit && editing === null}
				<button type="button" class="btn" onclick={() => (editing = 'new')} disabled={busy}>{t('roster.add')}</button>
			{/if}
			{#if students.length && !profileOpen}
				<button type="button" class="btn secondary" onclick={() => (profileOpen = true)} disabled={busy}>
					{t('roster.profileFill')}
				</button>
			{/if}
			{#if canEdit && students.length}
				<button type="button" class="btn secondary" onclick={removeAll} disabled={busy}>{t('roster.deleteAll')}</button>
			{/if}
		</div>
	{/if}
</section>

<style>
	.list li { display: block; }
	.actions { display: flex; gap: 0.75rem; flex-wrap: wrap; margin-top: 0.75rem; }
</style>
