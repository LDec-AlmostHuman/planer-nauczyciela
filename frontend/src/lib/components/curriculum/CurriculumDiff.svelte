<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { CurriculumUpdate } from '#lib/types.ts';

	/** Phase 10: what changed between podstawa versions - added, removed, changed (old vs new). */
	let { diff }: { diff: CurriculumUpdate['diff'] } = $props();

	const empty = $derived(!diff.added.length && !diff.removed.length && !diff.changed.length);
</script>

<h3>{t('curriculum.diffTitle')}</h3>
{#if empty}
	<p class="muted">{t('curriculum.noDiff')}</p>
{/if}
{#if diff.added.length}
	<details>
		<summary>{t('curriculum.added', { n: diff.added.length })}</summary>
		<ul class="list">
			{#each diff.added as r (r.code)}
				<li><span><span class="code">{r.code}</span> {r.text}</span></li>
			{/each}
		</ul>
	</details>
{/if}
{#if diff.removed.length}
	<details>
		<summary>{t('curriculum.removed', { n: diff.removed.length })}</summary>
		<ul class="list">
			{#each diff.removed as r (r.code)}
				<li><span><span class="code">{r.code}</span> {r.text}</span></li>
			{/each}
		</ul>
	</details>
{/if}
{#if diff.changed.length}
	<details open>
		<summary>{t('curriculum.changed', { n: diff.changed.length })}</summary>
		<ul class="list">
			{#each diff.changed as c (c.code)}
				<li>
					<span class="code">{c.code}</span>
					<dl>
						<dt class="muted">{t('curriculum.oldText')}</dt>
						<dd class="old">{c.old}</dd>
						<dt class="muted">{t('curriculum.newText')}</dt>
						<dd>{c.new}</dd>
					</dl>
				</li>
			{/each}
		</ul>
	</details>
{/if}

<style>
	h3 { font-size: 1rem; margin: 0.75rem 0 0.35rem; }
	details { margin-bottom: 0.4rem; }
	summary { cursor: pointer; font-weight: 550; }
	.list li { display: block; overflow-wrap: anywhere; padding: 0.5rem 0; }
	dl { margin: 0.35rem 0 0; display: grid; grid-template-columns: auto minmax(0, 1fr); gap: 0.2rem 0.75rem; }
	dd { margin: 0; }
	.old { text-decoration: line-through; color: var(--muted); }
</style>
