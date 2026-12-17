<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { label } from '#lib/studio.ts';
	import type { Phase } from '#lib/studio-types.ts';

	/** Lesson phases on a timeline with their minutes; the total is compared with the lesson length. */
	let { phases, duration }: { phases: Phase[]; duration: number } = $props();

	const total = $derived(phases.reduce((sum, p) => sum + (Number(p.minutes) || 0), 0));
	const starts = $derived(phases.map((_, i) => phases.slice(0, i).reduce((s, p) => s + (Number(p.minutes) || 0), 0)));
</script>

<ol class="timeline">
	{#each phases as ph, i (i)}
		<li>
			<div class="when">
				<strong>{t('studio.minutes', { n: ph.minutes })}</strong>
				<span class="muted">{t('studio.fromMinute', { n: starts[i] })}</span>
			</div>
			<div class="what">
				<strong>{ph.name}</strong>
				{#if ph.teacher}<p><span class="muted">{t('studio.phaseTeacher')}</span> {ph.teacher}</p>{/if}
				{#if ph.students}<p><span class="muted">{t('studio.phaseStudents')}</span> {ph.students}</p>{/if}
				{#if ph.materials?.length}
					<p class="chips">
						{#each ph.materials as m, j (j)}<span class="badge">{label('kind', m)}</span>{/each}
					</p>
				{/if}
			</div>
		</li>
	{/each}
</ol>
<p class={total === duration ? 'muted' : 'notice warn'}>{t('studio.phasesTotal', { total, duration })}</p>

<style>
	.timeline { list-style: none; margin: 0 0 0.5rem; padding: 0; border-left: 3px solid var(--accent-soft); }
	li { display: grid; grid-template-columns: 7rem minmax(0, 1fr); gap: 0.75rem; padding: 0.5rem 0 0.5rem 0.9rem; position: relative; }
	li::before {
		content: ''; position: absolute; left: -0.45rem; top: 0.8rem; width: 0.65rem; height: 0.65rem;
		border-radius: 999px; background: var(--accent);
	}
	.when { display: grid; align-content: start; }
	.what p { margin: 0.15rem 0 0; }
	.chips { display: flex; flex-wrap: wrap; gap: 0.3rem; }
	/* Phones: minutes above the phase instead of a separate column. */
	@media (max-width: 600px) {
		li { grid-template-columns: minmax(0, 1fr); gap: 0.15rem; }
		.when { display: flex; gap: 0.5rem; }
	}
</style>
