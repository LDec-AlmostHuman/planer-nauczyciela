<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { api } from '#lib/api.ts';
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { lines } from '#lib/programme.ts';
	import { curriculumStore } from '#lib/curriculum.svelte.ts';
	import { readingOptions, type ReadingOptionGroup } from '#lib/podstawa-readings.ts';
	import { loadReadings, readingStore } from '#lib/readings.svelte.ts';
	import type { Lesson, LessonDraft, Req } from '#lib/types.ts';
	import { newId } from '#lib/uuid.ts';
	import ReqEditor from '../plan/ReqEditor.svelte';
	import LiveProgress from '../LiveProgress.svelte';

	let {
		lesson,
		hours = 1,
		onsave,
		oncancel,
		onfail
	}: {
		lesson: Lesson;
		/** Phase 22 (C3): hours of the lesson's topic - its topic is shared by all of them. */
		hours?: number;
		onsave: (l: Lesson) => void;
		oncancel: () => void;
		onfail: (e: unknown) => void;
	} = $props();

	// Private copy of the lesson fields while editing.
	const start = untrack(() => lesson);
	let topic = $state(start.topic);
	let objectives = $state(start.objectives.join('\n'));
	let activities = $state(start.activities);
	let homework = $state(start.homework ?? '');
	let reading = $state(start.reading ?? '');
	// Phase 25 B3: the class's podstawa lists group by group, then the catalogue's other readings;
	// the catalogue alone where the podstawa has no lists.
	const readingGroups = $derived(readingOptions(curriculumStore.doc?.readings, readingStore.list));
	const listed = $derived(!!curriculumStore.doc?.readings?.length);
	const known = $derived(readingGroups.some((g) => g.options.some((o) => o.value === start.reading)));
	/** A group's label: its headings, the zakres rozszerzony's marked (its headings repeat the basic
	 * ones'), the obligatory ones marked; the catalogue's other readings last. */
	function groupLabel(g: ReadingOptionGroup): string {
		if (!g.heading) return t('readings.otherReadings');
		const heading = g.extended ? t('readings.groupExtended', { heading: g.heading }) : g.heading;
		return g.obligatory ? t('readings.groupObligatory', { heading }) : heading;
	}
	// Phase 10: requirement tags (copies, so cancelling leaves the lesson untouched).
	let reqs = $state<Req[]>((start.requirements ?? []).map((r) => ({ ...r })));
	// Phase 16 (the pilot teacher): culture references; homework only shown when the lesson already has some.
	let culture = $state((start.culture_refs ?? []).join('\n'));
	const showHomework = !!start.homework;
	let busy = $state(false);
	// Phase 16: "Temat - mogę zmienić i AI zmieni całą resztę?" - the suggestion fills this form.
	let suggesting = $state(false);
	let suggested = $state(false);
	let suggestError = $state('');
	// 2026-11-10: the page names the suggestion, so its live progress can be shown while it runs.
	let suggestId = $state('');
	const topicChanged = $derived(topic.trim() !== '' && topic.trim() !== start.topic.trim());

	// Phase 22 (B7): the suggestion is a paid request with an API key - after the tick.
	const cost = new CostGate();

	async function suggest(): Promise<boolean> {
		suggesting = true;
		suggested = false;
		suggestError = '';
		suggestId = newId();
		try {
			const d = await api<LessonDraft>('POST', `/api/lessons/${lesson.id}/suggest`, {
				topic: topic.trim(),
				progress_id: suggestId
			});
			objectives = d.objectives.join('\n');
			activities = d.activities;
			reqs = (d.requirements ?? []).map((r) => ({ ...r }));
			culture = (d.culture_refs ?? []).join('\n');
			if (d.homework && showHomework) homework = d.homework;
			suggested = true;
			return true;
		} catch (err) {
			suggestError = errorText(err);
			return false;
		} finally {
			suggesting = false;
		}
	}

	// The catalogue is normally loaded already by the lessons view; this reuses that request.
	onMount(() => {
		loadReadings().catch(onfail);
	});

	const id = $derived(`lesson-${lesson.id}`);

	async function save(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		try {
			const updated = await api<Lesson>('PUT', `/api/lessons/${lesson.id}`, {
				topic: topic.trim(),
				objectives: lines(objectives),
				activities: activities.trim(),
				homework: homework.trim() || null,
				reading: reading || null,
				requirements: reqs.map((r) => ({ ...r, text: r.text.trim() })).filter((r) => r.text),
				culture_refs: lines(culture)
			});
			onsave(updated);
		} catch (err) {
			onfail(err);
		} finally {
			busy = false;
		}
	}
</script>

<form onsubmit={save}>
	<div class="field">
		<label for="{id}-topic">{t('programme.topic')}</label>
		<input id="{id}-topic" bind:value={topic} maxlength="300" required />
		{#if hours > 1}<p class="muted shared">{t('plan.topicShared', { n: hours })}</p>{/if}
	</div>
	{#if topicChanged && !STATIC_DEMO}
		<div class="suggest">
			<p class="muted">{t('programme.suggestHint')}</p>
			<CostConfirm gate={cost} disabled={suggesting || busy} />
			<button type="button" class="btn secondary" onclick={() => cost.go(suggest)} disabled={suggesting || busy || !cost.ok}>
				{t('programme.suggest')}
			</button>
			{#if suggesting}<p class="muted" role="status">{t('programme.suggesting')}</p>
				<LiveProgress id={suggestId} />{/if}
			{#if suggested}<p class="notice ok" role="status">{t('programme.suggestDone')}</p>{/if}
			{#if suggestError}<p class="notice error">{suggestError}</p>{/if}
		</div>
	{/if}
	<div class="field">
		<label for="{id}-reading">{t('readings.label')}</label>
		<select id="{id}-reading" bind:value={reading}>
			<option value="">{t('readings.none')}</option>
			{#if start.reading && !known}<option value={start.reading}>{start.reading}</option>{/if}
			{#each readingGroups as g, k (k)}
				{#if listed}
					<optgroup label={groupLabel(g)}>
						{#each g.options as o (o.value)}<option value={o.value}>{o.label}</option>{/each}
					</optgroup>
				{:else}
					{#each g.options as o (o.value)}<option value={o.value}>{o.label}</option>{/each}
				{/if}
			{/each}
		</select>
	</div>
	<div class="field">
		<label for="{id}-obj">{t('programme.objectivesEdit')}</label>
		<textarea id="{id}-obj" bind:value={objectives}></textarea>
	</div>
	<div class="field">
		<label for="{id}-act">{t('programme.activities')}</label>
		<textarea id="{id}-act" bind:value={activities}></textarea>
	</div>
	<div class="field">
		<label for="{id}-cult">{t('programme.cultureRefsEdit')}</label>
		<textarea id="{id}-cult" bind:value={culture}></textarea>
	</div>
	{#if showHomework}
		<div class="field">
			<label for="{id}-hw">{t('programme.homework')}</label>
			<input id="{id}-hw" bind:value={homework} maxlength="500" />
		</div>
	{/if}
	<ReqEditor bind:reqs fid={id} />
	<div class="actions">
		<button type="submit" class="btn" disabled={busy || !topic.trim()}>{t('programme.saveLesson')}</button>
		<button type="button" class="btn secondary" onclick={oncancel} disabled={busy}>{t('common.cancel')}</button>
	</div>
</form>

<style>
	.shared { font-size: 0.85rem; margin: 0.25rem 0 0; }
	.actions { display: flex; gap: 0.75rem; flex-wrap: wrap; }
	.suggest { display: grid; gap: 0.4rem; justify-items: start; margin-bottom: 0.9rem; }
	.suggest p { margin: 0; }
</style>
