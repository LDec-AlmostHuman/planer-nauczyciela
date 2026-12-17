<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { NoteSection } from '#lib/studio-types.ts';
	import PupilText from './PupilText.svelte';

	/** Phase 22 (D2): the full note - sections with their explanation and points, "Słowniczek" and
	 * "Zapamiętaj"; the adapted version's sections too. */
	let {
		title = '',
		sections,
		terms = [],
		remember = []
	}: {
		title?: string;
		sections: NoteSection[];
		terms?: { term: string; explanation: string; example?: string | null }[];
		remember?: string[];
	} = $props();
</script>

{#if title}<h3>{title}</h3>{/if}
{#each sections as s, i (i)}
	<div class="pp-block">
		<h3>{s.title}</h3>
		<PupilText text={s.text} />
		{#if s.points?.length}
			<ul>
				{#each s.points as p, j (j)}<li>{p}</li>{/each}
			</ul>
		{/if}
	</div>
{/each}
{#if terms.length}
	<div class="pp-block">
		<h3>{t('pupilPage.terms')}</h3>
		<dl class="pp-terms">
			{#each terms as term, i (i)}
				<div>
					<dt>{term.term}</dt>
					<dd>
						{term.explanation}
						{#if term.example}<span class="pp-example">{term.example}</span>{/if}
					</dd>
				</div>
			{/each}
		</dl>
	</div>
{/if}
{#if remember.length}
	<div class="pp-remember">
		<h3>{t('pupilPage.remember')}</h3>
		<ul>
			{#each remember as r, i (i)}<li>{r}</li>{/each}
		</ul>
	</div>
{/if}
