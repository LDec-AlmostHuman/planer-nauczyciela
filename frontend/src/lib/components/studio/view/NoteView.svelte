<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { itemAnchor } from '#lib/studio-items.ts';
	import type { NoteContent } from '#lib/studio-types.ts';
	import ItemTools from '../item/ItemTools.svelte';
	import Paragraphs from './Paragraphs.svelte';

	/** Phase 21 (the pilot teacher: "Notatka dla ucznia"): sections of short points, the "słowniczek" and
	 * "Zapamiętaj". Each section ends with its item tools. Phase 22 (the pilot teacher's "Teoria"): each
	 * section's explanation in paragraphs before its points. */
	let { content }: { content: NoteContent } = $props();
</script>

<h4 class="title">{content.title}</h4>
{#each content.sections as s, i (i)}
	<section id={itemAnchor('note', `/sections/${i}`)}>
		<h4>{s.title}</h4>
		<Paragraphs text={s.text} />
		{#if s.points?.length}
			<ul>
				{#each s.points as p, j (j)}<li>{p}</li>{/each}
			</ul>
		{/if}
		<ItemTools path="/sections/{i}" />
	</section>
{/each}
{#if content.terms?.length}
	<h4>{t('studio.noteTerms')}</h4>
	<dl>
		{#each content.terms as term, i (i)}
			<dt>{term.term}</dt>
			<dd>
				{term.explanation}
				{#if term.example}<span class="example">{term.example}</span>{/if}
			</dd>
		{/each}
	</dl>
{/if}
{#if content.remember?.length}
	<div class="remember">
		<h4>{t('studio.noteRemember')}</h4>
		<ul>
			{#each content.remember as r, i (i)}<li>{r}</li>{/each}
		</ul>
	</div>
{/if}

<style>
	.title { font-size: 1.05rem; margin: 0 0 0.5rem; }
	section { margin-bottom: 0.75rem; }
	h4 { font-size: 0.95rem; margin: 0.75rem 0 0.35rem; }
	ul { margin: 0 0 0.35rem; padding-left: 1.25rem; display: grid; gap: 0.2rem; }
	dl { margin: 0; }
	dt { font-weight: 600; margin-top: 0.5rem; }
	dd { margin: 0.1rem 0 0 1rem; }
	.example { display: block; margin-top: 0.25rem; padding: 0.3rem 0.5rem; background: var(--accent-soft); border-radius: 6px; }
	.remember { margin-top: 0.75rem; padding: 0.5rem 0.85rem; border-left: 3px solid var(--accent); background: var(--accent-soft); border-radius: 6px; }
	.remember h4 { margin-top: 0.2rem; }
</style>
