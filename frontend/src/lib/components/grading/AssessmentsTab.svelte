<script lang="ts">
	import { api } from '#lib/api.ts';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { assessmentDraft, newAssessmentDraft, toAssessmentInput, type AssessmentDraft } from '#lib/grading-drafts.ts';
	import type { Assessment, Scale } from '#lib/grading-types.ts';
	import { t } from '#lib/i18n/translations.ts';
	import type { Student } from '#lib/roster-types.ts';
	import AssessmentForm from './AssessmentForm.svelte';
	import AssessmentList from './AssessmentList.svelte';
	import DesignPicker from './DesignPicker.svelte';
	import EntryGrid from './EntryGrid.svelte';

	/** "Oceny cząstkowe": the assessments list, the create/edit form, the studio quiz picker and the entry grid. */
	let {
		classId,
		assessments = $bindable(),
		students,
		scale,
		onfail
	}: {
		classId: string;
		assessments: Assessment[];
		students: Student[];
		scale: Scale | null;
		onfail: (e: unknown) => void;
	} = $props();

	const readonly = STATIC_DEMO;
	/** Open panel: the form (new or an assessment to edit) or the studio quiz picker. */
	let form = $state<{ initial: AssessmentDraft; id: string | null } | null>(null);
	let picking = $state(false);
	let openId = $state<string | null>(null);
	let busy = $state(false);
	const open = $derived(assessments.find((a) => a.id === openId) ?? null);

	function put(a: Assessment) {
		const i = assessments.findIndex((x) => x.id === a.id);
		assessments = i < 0 ? [a, ...assessments] : assessments.map((x) => (x.id === a.id ? a : x));
	}

	async function call(fn: () => Promise<void>) {
		busy = true;
		try {
			await fn();
		} catch (e) {
			onfail(e);
		} finally {
			busy = false;
		}
	}

	const save = (d: AssessmentDraft) =>
		call(async () => {
			const body = toAssessmentInput(d);
			const id = form?.id;
			const a = id
				? await api<Assessment>('PUT', `/api/assessments/${id}`, body)
				: await api<Assessment>('POST', `/api/classes/${classId}/assessments`, body);
			put(a);
			form = null;
			openId = a.id;
		});

	const fromDesign = (designId: string) =>
		call(async () => {
			const a = await api<Assessment>('POST', `/api/classes/${classId}/assessments/from-design/${designId}`);
			put(a);
			picking = false;
			openId = a.id;
		});

	function remove(a: Assessment) {
		if (!confirm(t('grading.confirmDelete', { title: a.title }))) return;
		call(async () => {
			await api('DELETE', `/api/assessments/${a.id}`);
			assessments = assessments.filter((x) => x.id !== a.id);
			if (openId === a.id) openId = null;
		});
	}

	function startNew() {
		picking = false;
		form = { initial: newAssessmentDraft(), id: null };
	}

	function startPick() {
		form = null;
		picking = true;
	}
</script>

{#if !readonly && !form && !picking}
	<div class="actions">
		<button type="button" class="btn" onclick={startNew}>{t('grading.add')}</button>
		<button type="button" class="btn secondary" onclick={startPick}>{t('grading.fromDesign')}</button>
	</div>
{/if}
{#if form}
	{#key form}
		<AssessmentForm
			initial={form.initial}
			editing={!!form.id}
			hasScale={!!scale}
			{busy}
			onsave={save}
			oncancel={() => (form = null)}
		/>
	{/key}
{/if}
{#if picking}
	<DesignPicker {classId} {busy} onpick={fromDesign} oncancel={() => (picking = false)} {onfail} />
{/if}
<AssessmentList
	{assessments}
	{openId}
	{readonly}
	{busy}
	onopen={(a) => (openId = openId === a.id ? null : a.id)}
	onedit={(a) => {
		picking = false;
		form = { initial: assessmentDraft(a), id: a.id };
	}}
	ondelete={remove}
/>
{#if open && students.length}
	{#key open.id}
		<EntryGrid assessment={open} {students} {scale} {readonly} onsaved={put} onclose={() => (openId = null)} {onfail} />
	{/key}
{/if}

<style>
	.actions { display: flex; gap: 0.75rem; flex-wrap: wrap; margin-bottom: 1rem; }
</style>
