<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { api } from '#lib/api.ts';
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { fmtDate, t } from '#lib/i18n/translations.ts';
	import type { Programme, ScopeRequest, Semester, SemesterInfo } from '#lib/types.ts';

	/**
	 * Phase 21 (plan I, the pilot teacher: "Na start: Utwórz nowy rozkład - ... Semestr, Łączna liczba godzin,
	 * Zakres materiału (wpisywany przez nauczyciela), Dodatkowe założenia"): the period with its
	 * dates and lessons in the class calendar, the hours (all of them unless fewer are wanted -
	 * the rest stays free as a reserve), the scope and the assumptions. School, class and subject
	 * come from the class itself.
	 */
	let {
		classId,
		busy,
		initial = null,
		oncreate,
		onfail
	}: {
		classId: string;
		busy: boolean;
		/** A draft plan made from a scope earlier: its choices fill the form again. */
		initial?: Programme | null;
		oncreate: (body: ScopeRequest) => Promise<boolean>;
		onfail: (e: unknown) => void;
	} = $props();

	let periods = $state<SemesterInfo[]>([]);
	// Private copies; later changes to `initial` are intentionally ignored.
	let semester = $state<Semester>(untrack(() => initial?.semester ?? 'year'));
	let hours = $state<number | null>(null);
	let scope = $state(untrack(() => initial?.brief?.scope ?? ''));
	let assumptions = $state(untrack(() => initial?.brief?.assumptions ?? ''));

	const chosen = $derived(periods.find((p) => p.code === semester) ?? null);
	// Phase 22 (C2): no lessons in the calendar - the teacher gives the hours (up to 400) and the
	// plan has numbers, not dates, until a timetable is added.
	const undated = $derived(chosen !== null && chosen.lessons === 0);
	const max = $derived(undated ? 400 : (chosen?.lessons ?? 0));
	/** The hours to start from: an undated period's are the teacher's own (kept on the plan). */
	const startHours = (p: SemesterInfo | undefined): number | null =>
		p && p.lessons === 0 ? (initial?.hours ?? null) : (p?.lessons ?? null);
	const hoursOk = $derived(hours !== null && Number.isInteger(hours) && hours >= 1 && hours <= max);
	const ready = $derived(!!scope.trim() && hoursOk);

	onMount(async () => {
		try {
			periods = await api<SemesterInfo[]>('GET', `/api/classes/${classId}/programme/semesters`);
			const p = periods.find((x) => x.code === semester);
			const kept = initial?.brief?.scope && p?.lessons ? p.lessons - (initial.reserve ?? 0) : null;
			hours = kept && kept > 0 ? kept : startHours(p);
		} catch (e) {
			onfail(e);
		}
	});

	function choose(code: Semester) {
		semester = code;
		hours = startHours(periods.find((p) => p.code === code));
	}

	// Phase 22 (B7): a new rozkład is written by the assistant - with a paid API key, after the tick.
	const cost = new CostGate();

	function submit(e: SubmitEvent) {
		e.preventDefault();
		const h = hours;
		if (ready && h !== null && cost.ok)
			cost.go(() => oncreate({ semester, hours: h, scope: scope.trim(), assumptions: assumptions.trim(), via_chat: false }));
	}

	// Phase 22 (B5): the same rozkład in the teacher's own chat - no assistant, nothing to pay.
	function viaChat() {
		const h = hours;
		if (ready && h !== null) oncreate({ semester, hours: h, scope: scope.trim(), assumptions: assumptions.trim(), via_chat: true });
	}
</script>

<h3>{t('programme.scopeTitle')}</h3>
<p class="lead">{t('programme.scopeLead')}</p>
<div class="notice warn">{t('programme.noStudentData')}</div>
<form onsubmit={submit}>
	<fieldset>
		<legend>{t('programme.semesterLabel')}</legend>
		{#each periods as p (p.code)}
			<label class="period">
				<input type="radio" name="semester" value={p.code} checked={semester === p.code} onchange={() => choose(p.code)} />
				<span>
					<strong>{t(`programme.semester_${p.code}`)}</strong>
					<span class="muted">
						{p.lessons
							? t('programme.semesterRange', { from: fmtDate(p.from), to: fmtDate(p.to), n: p.lessons })
							: t('programme.semesterRangeUndated', { from: fmtDate(p.from), to: fmtDate(p.to) })}
					</span>
				</span>
			</label>
		{/each}
		{#if semester !== 'year'}<p class="muted hint">{t('programme.semesterHint')}</p>{/if}
	</fieldset>
	<div class="field">
		<label for="sc-hours">{t('programme.hoursLabel')}</label>
		<p class="muted">{undated ? t('programme.hoursHelpUndated') : t('programme.hoursHelp', { max })}</p>
		<input id="sc-hours" class="hours" type="number" min="1" {max} step="1" bind:value={hours} />
		{#if !undated && hoursOk && hours !== null && hours < max}
			<p class="muted">{t('programme.hoursReserve', { n: max - hours })}</p>
		{/if}
	</div>
	<div class="field">
		<label for="sc-scope">{t('programme.scopeLabel')}</label>
		<textarea id="sc-scope" bind:value={scope} maxlength="2000" placeholder={t('programme.scopePlaceholder')} required></textarea>
	</div>
	<div class="field">
		<label for="sc-assumptions">{t('programme.assumptionsLabel')}</label>
		<textarea id="sc-assumptions" bind:value={assumptions} maxlength="2000" placeholder={t('programme.assumptionsPlaceholder')}></textarea>
	</div>
	<div class="actions">
		<CostConfirm gate={cost} disabled={busy} />
		<button type="submit" class="btn" disabled={busy || !ready || !cost.ok}>{t('programme.scopeCreate')}</button>
	</div>
	<!-- Phase 22 (B5, the pilot teacher's prototype: "Alternatywnie: przygotuj … w ChatGPT"). -->
	<div class="alt">
		<strong>{t('programme.chatAltTitle')}</strong>
		<small class="muted">{t('programme.chatAltHint')}</small>
		<button type="button" class="btn secondary" onclick={viaChat} disabled={busy || !ready}>{t('programme.chatStart')}</button>
	</div>
</form>

<style>
	h3 { margin: 0 0 0.35rem; font-size: 1.05rem; }
	form { margin-top: 1rem; }
	fieldset { border: none; padding: 0; margin: 0 0 0.9rem; min-width: 0; display: grid; gap: 0.35rem; }
	legend { font-weight: 550; padding: 0; margin-bottom: 0.35rem; }
	.period { display: flex; gap: 0.5rem; align-items: baseline; }
	.period > span { display: flex; flex-wrap: wrap; gap: 0 0.6rem; }
	.hint { font-size: 0.85rem; margin: 0.2rem 0 0; }
	.field p { margin: 0; }
	.field .hours { max-width: 8rem; }
	textarea { min-height: 4.5rem; }
	.actions { display: flex; gap: 0.75rem; flex-wrap: wrap; align-items: center; }
	.alt { display: grid; gap: 0.35rem; justify-items: start; margin-top: 1.25rem; padding-top: 1rem; border-top: 1px solid var(--border); }
</style>
