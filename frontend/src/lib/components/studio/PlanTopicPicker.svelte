<script lang="ts">
	import { untrack } from 'svelte';
	import { api } from '#lib/api.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { planTopics, type TopicGroup } from '#lib/plan-topics.ts';
	import type { Lesson, Programme } from '#lib/programme-types.ts';
	import type { WizardDraft } from '#lib/studio.ts';

	/** Phase 21 (the pilot teacher: "Temat lekcji: wpisuje nauczyciel lub z rozwijanego menu zaciąganego
	 * automatycznie z rozkładu materiału w danym semestrze"): the class's planned topics of this
	 * semester by dział. Choosing one fills the topic, which stays editable, and links the plan
	 * lesson. Shown only when the class has a plan with topics. */
	let { draft = $bindable() }: { draft: WizardDraft } = $props();

	let groups = $state<TopicGroup[]>([]);
	let chosen = $state('');

	/** Phase 27: the class the choice belongs to - coming back to this step keeps the chosen topic. */
	let of = untrack(() => draft.class_id);

	$effect(() => {
		const classId = draft.class_id;
		groups = [];
		chosen = '';
		if (classId !== of) draft.lesson_id = null;
		of = classId;
		if (!classId || classId === 'quick') return;
		let stale = false;
		load(classId)
			.then((g) => {
				if (stale) return;
				groups = g;
				const kept = draft.lesson_id;
				if (kept && g.some((x) => x.lessons.some((l) => l.id === kept))) chosen = kept;
			})
			// No plan, or it cannot be read: the topic is simply typed in.
			.catch(() => {});
		return () => {
			stale = true;
		};
	});

	async function load(classId: string): Promise<TopicGroup[]> {
		const p = await api<Programme | null>('GET', `/api/classes/${classId}/programme`);
		if (!p?.outline) return [];
		const lessons = await api<Lesson[]>('GET', `/api/programmes/${p.id}/lessons`);
		return planTopics(p.outline.units, lessons, new Date().toLocaleDateString('sv'));
	}

	function pick() {
		const lesson = groups.flatMap((g) => g.lessons).find((l) => l.id === chosen);
		draft.lesson_id = lesson?.id ?? null;
		if (!lesson) return;
		draft.topic = lesson.topic;
		// Phase 22 (C3): a topic of several hours is one pack, as long as all its hours.
		const minutes = Math.min(lesson.hours * 45, 180);
		if (minutes === 45 || minutes === 90) draft.duration = minutes === 45 ? '45' : '90';
		else {
			draft.duration = 'own';
			draft.own_minutes = minutes;
		}
	}
</script>

{#if groups.length}
	<div class="field">
		<label for="w-plan-topic">{t('studio.planTopic')}</label>
		<select id="w-plan-topic" bind:value={chosen} onchange={pick}>
			<option value="">{t('studio.planTopicNone')}</option>
			{#each groups as g, i (i)}
				<optgroup label={g.unit || t('studio.planTopicNoUnit')}>
					{#each g.lessons as l (l.id)}
						<option value={l.id}>{l.label}{l.hours > 1 ? ` (${t('plan.topicHours', { n: l.hours })})` : ''}</option>
					{/each}
				</optgroup>
			{/each}
		</select>
		<span class="muted hint">{t('studio.planTopicHint')}</span>
	</div>
{/if}

<style>
	.hint { font-size: 0.85rem; }
</style>
