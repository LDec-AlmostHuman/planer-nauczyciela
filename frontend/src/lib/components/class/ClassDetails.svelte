<script lang="ts">
	import { cat, subjectOf, yearLabel } from '#lib/catalog.ts';
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import type { ClassData } from '#lib/types.ts';

	let { data }: { data: ClassData } = $props();

	const rows = $derived<[TKey, string][]>(
		[
			['classes.school', data.school_name ?? ''],
			['classes.subject', subjectOf(data)],
			['classes.variant', cat('var', data.variant)],
			['classes.schoolType', cat('st', data.school_type)],
			['classes.studyForm', cat('sf', data.study_form)],
			['classes.grade', String(data.grade)],
			['classes.profile', data.profile ?? ''],
			['classes.qualification', cat('q', data.qualification)],
			['classes.voivodeship', cat('vv', data.voivodeship)],
			['classes.schoolYear', yearLabel(data.school_year)],
			['classes.cohort', cat('co', data.cohort)],
			['classes.graduating', t(data.graduating ? 'classes.yes' : 'classes.no')],
			['classes.teacher', data.teacher_name]
		].filter((r): r is [TKey, string] => !!r[1])
	);
</script>

<!-- Phase 20 (the pilot teacher, 2026-11-18: "Listing danych wyczerpujący, aż nadto"): the same list, folded. -->
<details>
	<summary>{t('classes.detailsSummary')}</summary>
	<dl>
		{#each rows as [key, value] (key)}
			<dt class="muted">{t(key)}</dt>
			<dd>{value}</dd>
		{/each}
	</dl>
</details>

<style>
	dl { display: grid; grid-template-columns: minmax(10rem, max-content) 1fr; gap: 0.35rem 1rem; margin: 0; }
	dd { margin: 0; }
	summary { cursor: pointer; margin-bottom: 0.5rem; }
</style>
