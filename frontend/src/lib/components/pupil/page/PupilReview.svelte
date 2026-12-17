<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { ExitTicketContent } from '#lib/studio-types.ts';

	/**
	 * Phase 22 (D2, the pilot teacher's "Powtórka"): the exit ticket, the self-check list and the check
	 * question with its hint - as the pupils' DOCX (`docx_more`). The correct option and the
	 * feedback are the teacher's (answer key); the pupils' module of Phase 23 will check the answer
	 * in the pupil's browser. Phase 23: `online` - the pupils' page of the class shows the ticket
	 * only; the checklist and the check question are its tab "Sprawdź, co potrafisz".
	 */
	let { content, online = false }: { content: ExitTicketContent; online?: boolean } = $props();
	const q = $derived(online ? null : (content.check ?? null));
</script>

<div class="pp-ticket">
	<h3>{content.title}</h3>
	<p class="pp-name">{t('pupilPage.ticketName')}</p>
	<ol>
		{#each content.prompts as p, i (i)}
			<li>
				<p class="pp-text">{p.text}</p>
				{#if p.options?.length}
					<ul class="pp-boxes">
						{#each p.options as o, j (j)}<li>{o}</li>{/each}
					</ul>
				{:else}
					<div class="pp-lines" style="--n: 1" aria-hidden="true"></div>
				{/if}
			</li>
		{/each}
	</ol>
</div>
{#if !online && content.checklist?.length}
	<div class="pp-block">
		<h3>{t('pupilPage.checklist')}</h3>
		<ul class="pp-boxes">
			{#each content.checklist as c, i (i)}<li>{c}</li>{/each}
		</ul>
	</div>
{/if}
{#if q}
	<div class="pp-check">
		<h3>{t('pupilPage.checkQuestion')}</h3>
		<p class="pp-text">{q.text}</p>
		<ol class="pp-options">
			{#each q.options as o, i (i)}<li>{o}</li>{/each}
		</ol>
		{#if q.hint}<p class="pp-hint">{t('pupilPage.checkHint', { text: q.hint })}</p>{/if}
	</div>
{/if}
