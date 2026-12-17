<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { label } from '#lib/studio.ts';
	import type { Proposal, StudentInput } from '#lib/studio-types.ts';
	import PhaseTimeline from './PhaseTimeline.svelte';
	import ProposalExtras from './ProposalExtras.svelte';
	import StudentVoice from './round/StudentVoice.svelte';

	/**
	 * Read-only lesson design: goal, criteria, requirements, form, timed phases and the rest.
	 * Phase 11: `voice` - the students' answers summary ("Głos uczniów"), when the design has one.
	 */
	let { proposal, duration, voice = null }: { proposal: Proposal; duration: number; voice?: StudentInput | null } = $props();
</script>

<div class="proposal">
	{#each proposal.warnings as w, i (i)}
		<p class="notice warn">{w}</p>
	{/each}

	<h3>{proposal.title}</h3>
	<div>
		<h4>{t('studio.goal')}</h4>
		<p>{proposal.goal}</p>
	</div>
	{#if proposal.success_criteria.length}
		<div>
			<h4>{t('studio.criteria')}</h4>
			<ul>
				{#each proposal.success_criteria as c, i (i)}<li>{c}</li>{/each}
			</ul>
		</div>
	{/if}
	{#if proposal.requirements.length}
		<div>
			<h4>{t('studio.requirements')}</h4>
			<ul>
				{#each proposal.requirements as r, i (i)}
					<li>{#if r.code}<span class="code">{r.code}</span> {/if}{r.text}</li>
				{/each}
			</ul>
		</div>
	{/if}
	<div>
		<h4>{t('studio.form')}</h4>
		<p><span class="badge">{label('form', proposal.form)}</span></p>
		{#if proposal.form_reason}<p class="muted">{proposal.form_reason}</p>{/if}
	</div>
	<div>
		<h4>{t('studio.phases')}</h4>
		<PhaseTimeline phases={proposal.phases} {duration} />
	</div>
	<ProposalExtras {proposal} />
	{#if voice}<StudentVoice input={voice} />{/if}
</div>

<style>
	.proposal { display: grid; gap: 1rem; overflow-wrap: anywhere; }
	.proposal p { margin: 0 0 0.35rem; }
	h3 { font-size: 1.1rem; margin: 0; }
	h4 { font-size: 0.95rem; margin: 0 0 0.35rem; }
	ul { margin: 0; padding-left: 1.25rem; }
</style>
