<script lang="ts">
	import { untrack } from 'svelte';
	import { t } from '#lib/i18n/translations.ts';
	import { lines } from '#lib/programme.ts';
	import type { Phase, Proposal } from '#lib/studio-types.ts';

	/** Teacher's own edits of the proposal: title, goal, success criteria and the phases. */
	let {
		proposal,
		busy,
		onsave,
		oncancel
	}: { proposal: Proposal; busy: boolean; onsave: (p: Proposal) => void; oncancel: () => void } = $props();

	// Private copy while editing; the remaining fields are sent back as received.
	const start = untrack(() => $state.snapshot(proposal) as Proposal);
	let title = $state(start.title);
	let goal = $state(start.goal);
	let criteria = $state(start.success_criteria.join('\n'));
	let phases = $state<Phase[]>(start.phases.map((p) => ({ ...p })));

	const total = $derived(phases.reduce((s, p) => s + (Number(p.minutes) || 0), 0));

	function addPhase() {
		phases.push({ name: '', minutes: 5, teacher: '', students: '', materials: [] });
	}

	function removePhase(p: Phase) {
		phases = phases.filter((x) => x !== p);
	}

	function save(e: SubmitEvent) {
		e.preventDefault();
		onsave({
			...start,
			title: title.trim(),
			goal: goal.trim(),
			success_criteria: lines(criteria),
			phases: phases
				.filter((p) => p.name.trim())
				.map((p) => ({
					...p,
					name: p.name.trim(),
					minutes: Math.min(180, Math.max(1, Math.floor(Number(p.minutes) || 0))),
					teacher: p.teacher.trim(),
					students: p.students.trim()
				}))
		});
	}
</script>

<form onsubmit={save}>
	<div class="field">
		<label for="pe-title">{t('studio.proposalName')}</label>
		<input id="pe-title" bind:value={title} maxlength="300" required />
	</div>
	<div class="field">
		<label for="pe-goal">{t('studio.goal')}</label>
		<textarea id="pe-goal" bind:value={goal} required></textarea>
	</div>
	<div class="field">
		<label for="pe-crit">{t('studio.criteriaEdit')}</label>
		<textarea id="pe-crit" bind:value={criteria}></textarea>
	</div>
	<h4>{t('studio.phases')}</h4>
	{#each phases as p, i (p)}
		<fieldset class="phase">
			<div class="row">
				<div class="field name">
					<label for="pe-{i}-name">{t('studio.phaseName')}</label>
					<input id="pe-{i}-name" bind:value={p.name} maxlength="200" />
				</div>
				<div class="field min">
					<label for="pe-{i}-min">{t('studio.phaseMinutes')}</label>
					<input id="pe-{i}-min" type="number" min="1" max="180" bind:value={p.minutes} />
				</div>
			</div>
			<div class="field">
				<label for="pe-{i}-t">{t('studio.phaseTeacher')}</label>
				<textarea id="pe-{i}-t" bind:value={p.teacher}></textarea>
			</div>
			<div class="field">
				<label for="pe-{i}-s">{t('studio.phaseStudents')}</label>
				<textarea id="pe-{i}-s" bind:value={p.students}></textarea>
			</div>
			<button type="button" class="btn secondary" onclick={() => removePhase(p)}>{t('studio.removePhase')}</button>
		</fieldset>
	{/each}
	<button type="button" class="btn secondary add" onclick={addPhase}>{t('studio.addPhase')}</button>
	<p class="muted">{t('studio.phasesSum', { total })}</p>
	<div class="actions">
		<button type="submit" class="btn" disabled={busy || !title.trim() || !phases.some((p) => p.name.trim())}>{t('studio.saveProposal')}</button>
		<button type="button" class="btn secondary" onclick={oncancel} disabled={busy}>{t('common.cancel')}</button>
	</div>
</form>

<style>
	h4 { font-size: 0.95rem; margin: 0.5rem 0; }
	.phase { border: 1px solid var(--border); border-radius: var(--radius); padding: 0.75rem 1rem; margin: 0 0 0.75rem; min-width: 0; }
	.row { display: flex; flex-wrap: wrap; gap: 0 0.75rem; }
	.name { flex: 1 1 200px; }
	.min { flex: 0 1 7rem; }
	.field textarea { min-height: 3.5rem; }
	.add { margin-bottom: 0.5rem; }
	.actions { display: flex; gap: 0.75rem; flex-wrap: wrap; }
</style>
