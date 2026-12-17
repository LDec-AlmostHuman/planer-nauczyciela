<script lang="ts">
	import { untrack } from 'svelte';
	import { cat } from '#lib/catalog.ts';
	import { guessSubject, roman } from '#lib/classes.ts';
	import { t } from '#lib/i18n/translations.ts';
	import type { ClassInput, ClassSummary, Reference } from '#lib/types.ts';

	/** Phase 21 (the pilot teacher, "Tworzenie klas i przedmiotów"): the five fields a class needs - school
	 * type, profile typed in, grade I-VIII, lesson length, subject typed in. Earlier profiles and
	 * subjects are offered as suggestions. The typed subject keeps the catalog code the podstawa
	 * is found by (`guessSubject`) unless the teacher chose it under "Więcej o klasie" (`picked`). */
	let {
		data = $bindable(),
		minutes = $bindable(),
		picked,
		reference,
		known
	}: {
		data: ClassInput;
		minutes: number;
		picked: boolean;
		reference: Reference | null;
		known: ClassSummary[];
	} = $props();

	const GRADES = [1, 2, 3, 4, 5, 6, 7, 8];
	const LENGTHS = ['45', '90', 'own'] as const;

	const start = untrack(() => minutes);
	let length = $state<(typeof LENGTHS)[number]>(start === 45 ? '45' : start === 90 ? '90' : 'own');
	let ownMinutes = $state(start !== 45 && start !== 90 ? start : 60);
	let subjectText = $state(untrack(() => data.subject_name || (data.subject ? cat('sub', data.subject) : '')));

	const labels = $derived(Object.fromEntries((reference?.subjects ?? []).map((c) => [c, cat('sub', c)])));
	const unique = (list: (string | null | undefined)[]) => [...new Set(list.map((s) => s?.trim()).filter(Boolean))] as string[];
	const subjects = $derived(
		unique([...known.map((c) => c.subject_name), ...(reference?.subjects ?? []).filter((c) => c !== 'inny').map((c) => cat('sub', c))])
	);
	const profiles = $derived(unique(known.map((c) => c.profile)));

	$effect(() => {
		minutes = length === 'own' ? Math.floor(Number(ownMinutes) || 0) : Number(length);
	});

	/** The typed subject: a catalog name sets its code; any other name is kept as the teacher's
	 * own and, unless the code was chosen by hand, decides the code too. */
	function applySubject() {
		const g = guessSubject(subjectText, data.school_type, labels);
		if (g.exact) {
			data.subject = g.code;
			data.subject_name = '';
		} else {
			data.subject_name = subjectText.trim();
			if (!picked) data.subject = g.code;
		}
	}
</script>

<div class="grid">
	<div class="field">
		<label for="c-type">{t('classes.schoolType')}</label>
		<select id="c-type" bind:value={data.school_type} onchange={applySubject} required>
			<option value="" disabled>{t('classes.choose')}</option>
			{#each reference?.school_types ?? [] as code (code)}<option value={code}>{cat('st', code)}</option>{/each}
		</select>
	</div>
	<div class="field">
		<label for="c-profile">{t('classes.profile')}</label>
		<input id="c-profile" list="c-profiles" bind:value={data.profile} maxlength="120" placeholder={t('classes.profilePlaceholder')} />
		<datalist id="c-profiles">{#each profiles as p (p)}<option value={p}></option>{/each}</datalist>
	</div>
	<div class="field">
		<label for="c-grade">{t('classes.grade')}</label>
		<select id="c-grade" bind:value={data.grade}>
			{#each GRADES as g (g)}<option value={g}>{roman(g)}</option>{/each}
		</select>
	</div>
	<div class="field">
		<label for="c-subject">{t('classes.subject')}</label>
		<input
			id="c-subject"
			list="c-subjects"
			bind:value={subjectText}
			oninput={applySubject}
			maxlength="80"
			placeholder={t('classes.subjectPlaceholder')}
			required
		/>
		<datalist id="c-subjects">{#each subjects as s (s)}<option value={s}></option>{/each}</datalist>
	</div>
</div>
{#if data.school_type === 'spec_sp'}
	<!-- Phase 25 B7 (2026-12-12): the closed field cuts this name to "Szkoła podstawowa - ucz…"; under
	     the row, so the fields beside it keep their height (as B1). -->
	<p class="muted hint">{t('classes.specialPrimaryHint')}</p>
{/if}
<fieldset>
	<legend>{t('classes.lessonLength')}</legend>
	<div class="choices">
		{#each LENGTHS as l (l)}
			<label class="check">
				<input type="radio" name="c-length" value={l} bind:group={length} />
				{l === 'own' ? t('classes.lessonOwn') : t('studio.minutes', { n: l })}
			</label>
		{/each}
		{#if length === 'own'}
			<span class="field own">
				<input type="number" min="10" max="180" bind:value={ownMinutes} aria-label={t('classes.lessonOwnLabel')} />
			</span>
		{/if}
	</div>
</fieldset>

<style>
	.grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 0 1rem; }
	fieldset { border: none; padding: 0; margin: 0 0 0.5rem; min-width: 0; }
	legend { font-size: 0.9rem; color: var(--muted); padding: 0; margin-bottom: 0.3rem; }
	.choices { display: flex; flex-wrap: wrap; gap: 0.5rem 1.25rem; align-items: center; }
	.check { display: flex; gap: 0.4rem; align-items: center; }
	.own { width: 6.5rem; margin: 0; }
	.hint { font-size: 0.85rem; margin: 0 0 0.75rem; }
</style>
