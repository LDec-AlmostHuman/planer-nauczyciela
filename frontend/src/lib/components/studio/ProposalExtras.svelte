<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { readingText } from '#lib/podstawa-readings.ts';
	import { label } from '#lib/studio.ts';
	import type { Proposal } from '#lib/studio-types.ts';

	/** Second half of the proposal: adaptations, exercises, animation script, pack scope, provenance. */
	let { proposal }: { proposal: Proposal } = $props();
</script>

{#if proposal.adaptations.length}
	<div>
		<h4>{t('studio.adaptations')}</h4>
		<table>
			<thead>
				<tr><th>{t('studio.need')}</th><th>{t('studio.reaction')}</th></tr>
			</thead>
			<tbody>
				{#each proposal.adaptations as a, i (i)}
					<tr><td>{a.need}</td><td>{a.reaction}</td></tr>
				{/each}
			</tbody>
		</table>
	</div>
{/if}
{#if proposal.exercises.length}
	<div>
		<h4>{t('studio.exercises')}</h4>
		<ul>
			{#each proposal.exercises as x, i (i)}
				<li><strong>{x.title}</strong> <span class="badge">{label('ex', x.kind)}</span> - {x.description}</li>
			{/each}
		</ul>
	</div>
{/if}
{#if proposal.readings?.length}
	<div>
		<h4>{t('readings.fromPodstawa')}</h4>
		<ul>
			{#each proposal.readings as r (r.code)}
				<li>{readingText(r.text)}{#if r.obligatory}{' '}<span class="badge" title={t('readings.obligatoryHint')}>{t('readings.obligatory')}</span>{/if}</li>
			{/each}
		</ul>
	</div>
{/if}
{#if proposal.culture_refs?.length}
	<div>
		<h4>{t('studio.cultureRefs')}</h4>
		<ul>
			{#each proposal.culture_refs as r, i (i)}<li>{r}</li>{/each}
		</ul>
	</div>
{/if}
{#if proposal.animation_script}
	<details>
		<summary>{t('studio.animationScript')}</summary>
		<p class="text">{proposal.animation_script}</p>
	</details>
{/if}
{#if proposal.pack_scope.length}
	<div>
		<h4>{t('studio.packScope')}</h4>
		<p class="chips">
			{#each proposal.pack_scope as k (k)}<span class="badge">{label('kind', k)}</span>{/each}
		</p>
	</div>
{/if}
{#if proposal.provenance.length}
	<div>
		<h4>{t('studio.provenance')}</h4>
		<ul>
			{#each proposal.provenance as p, i (i)}
				<li>{p.item} <span class="muted">- {p.source === 'ai' ? t('studio.aiAddition') : p.source}</span></li>
			{/each}
		</ul>
	</div>
{/if}

<style>
	h4 { font-size: 0.95rem; margin: 0 0 0.35rem; }
	ul { margin: 0; padding-left: 1.25rem; }
	li { margin-bottom: 0.2rem; }
	table { width: 100%; border-collapse: collapse; table-layout: fixed; }
	th, td { text-align: left; vertical-align: top; padding: 0.4rem 0.5rem; border-bottom: 1px solid var(--border); overflow-wrap: anywhere; }
	th { font-weight: 500; color: var(--muted); font-size: 0.9rem; }
	summary { cursor: pointer; font-weight: 550; }
	.text { white-space: pre-line; margin: 0.5rem 0 0; }
	.chips { display: flex; flex-wrap: wrap; gap: 0.3rem; margin: 0; }
</style>
