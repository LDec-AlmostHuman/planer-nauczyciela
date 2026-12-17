<script lang="ts">
	import { cat, yearLabel } from '#lib/catalog.ts';
	import { autoName, classVariants, keptVariant, VOCATIONAL } from '#lib/classes.ts';
	import { t } from '#lib/i18n/translations.ts';
	import type { ClassInput, Reference } from '#lib/types.ts';
	import CodeOrOwn from '../CodeOrOwn.svelte';

	/** The class data beyond the pilot teacher's five fields (Phase 21, under "Więcej o klasie"): the name
	 * (empty: grade and profile), the subject's place in the podstawa, form of study,
	 * qualification, school year, start and the last year. These were the "Dane klasy" fields
	 * before Phase 21. Choosing the podstawa subject by hand sets `picked`, so typing the
	 * subject no longer changes it. */
	let {
		data = $bindable(),
		picked = $bindable(),
		reference,
		schools = []
	}: { data: ClassInput; picked: boolean; reference: Reference | null; schools?: string[] } = $props();

	const vocational = $derived(VOCATIONAL.includes(data.school_type));
	/** Phase 25 stage 3b: the official variants of the subject's podstawa (języki obce, łaciński),
	 * each with requirements of its own. A subject without variants has none; one with them starts
	 * on its first, the most common (a first language continued, łacina from the start). */
	/** Phase 25 stage 3d (2026-12-11): the subjects with a podstawa loaded for this school type come
	 * first; every other subject stays offered below them. */
	const withPodstawa = $derived(reference?.podstawa_subjects?.[data.school_type] ?? []);
	const others = $derived((reference?.subjects ?? []).filter((c) => !withPodstawa.includes(c)));
	// Stage 3c (2026-12-11): per school type - branżowa II names variants of its own; stage 4a:
	// in szkoła podstawowa per the text of the class's grade and year (the new one has levels);
	// stage 4b: none in classes I-III.
	const variants = $derived(classVariants(reference, data));
	const variantHint = $derived(
		variants.includes('iii1')
			? 'classes.variantHint'
			: variants.includes('a2')
				? 'classes.variantHintSp'
				: 'classes.variantHintPlain'
	);
	// 2026-12-12: decided by `keptVariant`, which waits for the reference (see there).
	$effect(() => {
		const kept = keptVariant(reference, data);
		if (kept !== (data.variant ?? null)) data.variant = kept;
	});
</script>

<div class="grid">
	<div class="field">
		<label for="c-name">{t('classes.name')}</label>
		<input id="c-name" bind:value={data.name} maxlength="40" placeholder={autoName(data)} />
	</div>
	<div class="field">
		<label for="c-area">{t('classes.subjectArea')}</label>
		<select id="c-area" bind:value={data.subject} onchange={() => (picked = true)}>
			<option value="" disabled>{t('classes.choose')}</option>
			{#if withPodstawa.length}
				<optgroup label={t('classes.subjectsWithPodstawa')}>
					{#each withPodstawa as code (code)}<option value={code}>{cat('sub', code)}</option>{/each}
				</optgroup>
				<optgroup label={t('classes.subjectsOther')}>
					{#each others as code (code)}<option value={code}>{cat('sub', code)}</option>{/each}
				</optgroup>
			{:else}
				{#each reference?.subjects ?? [] as code (code)}<option value={code}>{cat('sub', code)}</option>{/each}
			{/if}
		</select>
		<span class="muted hint">{t('classes.subjectAreaHint')}</span>
	</div>
	{#if variants.length}
		<!-- A row of its own: its labels are long, and its hint must not stretch the fields beside it. -->
		<div class="field wide">
			<label for="c-variant">{t('classes.variant')}</label>
			<select id="c-variant" bind:value={data.variant}>
				{#each variants as code (code)}<option value={code}>{cat('var', code)}</option>{/each}
			</select>
			<span class="muted hint"
				>{t(variantHint)}</span
			>
		</div>
	{/if}
	<div class="field">
		<label for="c-form">{t('classes.studyForm')}</label>
		<select id="c-form" bind:value={data.study_form} required>
			{#each reference?.study_forms ?? [] as code (code)}<option value={code}>{cat('sf', code)}</option>{/each}
		</select>
	</div>
	{#if vocational}
		<div class="field">
			<label for="c-qual">{t('classes.qualification')}</label>
			<!-- Phase 24 B: "inna (wpisz)" - a qualification the list does not have yet. -->
			<CodeOrOwn
				bind:value={data.qualification}
				codes={reference?.qualifications ?? []}
				label={(code) => cat('q', code)}
				id="c-qual"
				noneLabel={t('classes.none')}
				ownLabel={t('classes.ownQualification')}
				ownPlaceholder={t('classes.ownQualificationPlaceholder')}
				max={120}
			/>
		</div>
	{/if}
	<div class="field">
		<label for="c-year">{t('classes.schoolYear')}</label>
		<select id="c-year" bind:value={data.school_year} required>
			<option value="" disabled>{t('classes.choose')}</option>
			{#each reference?.school_years ?? [] as y (y.id)}<option value={y.id}>{yearLabel(y.id)}</option>{/each}
		</select>
	</div>
	<div class="field">
		<label for="c-cohort">{t('classes.cohort')}</label>
		<select id="c-cohort" bind:value={data.cohort}>
			<option value="sep">{cat('co', 'sep')}</option>
			<option value="feb">{cat('co', 'feb')}</option>
		</select>
	</div>
	<!-- Phase 24 E: the class's school - on its documents in place of the licence's name; the
	     schools of earlier classes are offered. A row of its own, so its hint does not stretch
	     the fields beside it. -->
	<div class="field wide">
		<label for="c-school">{t('classes.school')}</label>
		<input id="c-school" list="c-schools" bind:value={data.school_name} maxlength="120" placeholder={t('classes.schoolPlaceholder')} />
		<datalist id="c-schools">{#each schools as s (s)}<option value={s}></option>{/each}</datalist>
		<span class="muted hint">{t('classes.schoolHint')}</span>
	</div>
</div>
<label class="check">
	<input type="checkbox" bind:checked={data.graduating} />
	{t('classes.graduating')}
</label>

<style>
	/* 2026-12-12 (Phase 25 B1): `align-items: start` - a field is a grid itself, so stretched to a
	   row made taller by its neighbour's hint it grew its own box ("Nazwa klasy" beside the subject). */
	.grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 0 1rem; align-items: start; }
	.check { display: flex; gap: 0.5rem; align-items: center; }
	.hint { font-size: 0.85rem; }
	.wide { grid-column: 1 / -1; }
	.wide input,
	.wide select { max-width: 40rem; }
</style>
