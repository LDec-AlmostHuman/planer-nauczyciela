<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { label } from '#lib/studio.ts';
	import { itemAnchor } from '#lib/studio-items.ts';
	import type { QuizContent, TestContent } from '#lib/studio-types.ts';
	import ItemTools from '../item/ItemTools.svelte';
	import TestScale from './TestScale.svelte';

	/** Knowledge check: variants A and B side by side, answers behind "Klucz odpowiedzi".
	 * Each question ends with its item tools (Phase 09). Phase 21: the test (sprawdzian) has the
	 * same groups, with its grading scale instead of the quiz's grading rule. */
	let { content, kind = 'quiz' }: { content: QuizContent | TestContent; kind?: 'quiz' | 'test' } = $props();
</script>

<p><strong>{content.title}</strong> <span class="badge">{t('studio.minutes', { n: content.minutes })}</span></p>
<div class="variants">
	{#each content.variants as v, vi (v.name)}
		<section class="variant">
			<h4>{t('studio.quizVariant', { name: v.name })}</h4>
			<ol>
				{#each v.questions as q, i (i)}
					<li id={itemAnchor(kind, `/variants/${vi}/questions/${i}`)}>
						<p class="text">{q.text} <span class="muted">{t('studio.points', { n: q.points })}</span></p>
						{#if q.options?.length}
							<ol class="options" type="a">
								{#each q.options as o, j (j)}<li>{o}</li>{/each}
							</ol>
						{/if}
						<span class="muted kind">{label('qkind', q.kind)}</span>
						<ItemTools path="/variants/{vi}/questions/{i}" />
					</li>
				{/each}
			</ol>
			<details>
				<summary>{t('studio.answerKey')}</summary>
				<ol>
					{#each v.questions as q, i (i)}<li class="text">{q.answer}</li>{/each}
				</ol>
			</details>
		</section>
	{/each}
</div>
{#if 'grading' in content && content.grading}
	<h4>{t('studio.grading')}</h4>
	<p class="text">{content.grading}</p>
{/if}
{#if 'scale' in content}
	<TestScale {content} />
{/if}

<style>
	p { margin: 0 0 0.35rem; }
	.variants { display: grid; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); gap: 1rem; margin: 0.5rem 0; }
	.variant { border: 1px solid var(--border); border-radius: var(--radius); padding: 0.85rem 1rem; min-width: 0; }
	h4 { font-size: 0.95rem; margin: 0 0 0.5rem; }
	ol { margin: 0 0 0.5rem; padding-left: 1.25rem; display: grid; gap: 0.4rem; }
	.options { gap: 0.1rem; margin: 0.2rem 0; }
	.kind { font-size: 0.8rem; }
	.text { white-space: pre-line; }
	summary { cursor: pointer; font-weight: 550; }
	details ol { margin-top: 0.5rem; }
</style>
