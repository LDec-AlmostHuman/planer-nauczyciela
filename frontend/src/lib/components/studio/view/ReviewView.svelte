<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { ExitTicketContent } from '#lib/studio-types.ts';
	import { correctOption } from '#lib/studio-full-pack-types.ts';

	/** Phase 22 (the pilot teacher's "Powtórka"): the self-check list and the check question after the exit
	 * ticket; the correct option is marked here for the teacher (the pupils' page will ask). */
	let { content }: { content: ExitTicketContent } = $props();
	const q = $derived(content.check ?? null);
	const correct = $derived(q ? correctOption(q) : null);
</script>

{#if content.checklist?.length || q}
	<section class="review">
		<h4>{t('studio.exitReviewTitle')}</h4>
		{#if content.checklist?.length}
			<h5>{t('studio.checklist')}</h5>
			<ul class="checks">{#each content.checklist as c, i (i)}<li>☐ {c}</li>{/each}</ul>
		{/if}
		{#if q}
			<h5>{t('studio.checkQuestion')}</h5>
			<p>{q.text}</p>
			<ol type="a">
				{#each q.options as o, i (i)}<li class:correct={i === correct}>{o}</li>{/each}
			</ol>
			{#if q.hint}<p class="muted"><strong>{t('studio.checkHint')}:</strong> {q.hint}</p>{/if}
			{#if q.feedback}<p class="muted"><strong>{t('studio.checkFeedback')}:</strong> {q.feedback}</p>{/if}
		{/if}
	</section>
{/if}

<style>
	.review { margin-top: 1rem; padding: 0.6rem 0.9rem; border-left: 3px solid var(--accent); background: var(--accent-soft); border-radius: 6px; max-width: 36rem; }
	h4 { font-size: 1rem; margin: 0 0 0.4rem; }
	h5 { font-size: 0.9rem; margin: 0.5rem 0 0.25rem; }
	.checks { list-style: none; padding-left: 0.25rem; margin: 0; display: grid; gap: 0.2rem; }
	ol { margin: 0.2rem 0 0.4rem; padding-left: 1.5rem; }
	.correct { font-weight: 600; }
	.correct::after { content: ' ✓'; }
	p { margin: 0.2rem 0; }
</style>
