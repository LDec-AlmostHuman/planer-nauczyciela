<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { label } from '#lib/studio.ts';
	import { itemAnchor } from '#lib/studio-items.ts';
	import type { ExitTicketContent } from '#lib/studio-types.ts';
	import ItemTools from '../item/ItemTools.svelte';
	import ReviewView from './ReviewView.svelte';

	/** Phase 21 (the pilot teacher: "Bilet wyjścia"): one ticket as the pupils get it; the DOCX prints four
	 * (up to two prompts) or three to an A4 page, to cut apart. Each prompt has its item tools. */
	let { content }: { content: ExitTicketContent } = $props();
	const perPage = $derived(content.prompts.length <= 2 ? 4 : 3);
</script>

<div class="ticket">
	<h4>{content.title}</h4>
	<ol>
		{#each content.prompts as p, i (i)}
			<li id={itemAnchor('exit_ticket', `/prompts/${i}`)}>
				<p class="text">{p.text}</p>
				{#if p.options?.length}
					<ul class="options">
						{#each p.options as o, j (j)}<li>☐ {o}</li>{/each}
					</ul>
				{/if}
				{#if p.kind}<span class="muted kind">{label('pkind', p.kind)}</span>{/if}
				<ItemTools path="/prompts/{i}" />
			</li>
		{/each}
	</ol>
</div>
<p class="muted">{t('studio.ticketPrint', { n: perPage })}</p>
<ReviewView {content} />

<style>
	.ticket { border: 1px dashed var(--border); border-radius: var(--radius); padding: 0.85rem 1rem; max-width: 36rem; }
	h4 { font-size: 1rem; margin: 0 0 0.5rem; }
	ol { margin: 0; padding-left: 1.25rem; display: grid; gap: 0.6rem; }
	.text { margin: 0; white-space: pre-line; }
	.options { list-style: none; padding-left: 0.25rem; margin: 0.25rem 0; display: flex; flex-wrap: wrap; gap: 0.25rem 1rem; }
	.kind { font-size: 0.8rem; }
	p.muted { margin: 0.5rem 0 0; font-size: 0.9rem; }
</style>
