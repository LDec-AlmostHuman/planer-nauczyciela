<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { label } from '#lib/studio.ts';
	import type { Proposal } from '#lib/studio-types.ts';

	/** "Pokaż różne możliwości": alternative designs side by side, the teacher picks one. */
	let { variants, busy, onchoose }: { variants: Proposal[]; busy: boolean; onchoose: (index: number) => void } = $props();
</script>

<section class="card">
	<h2>{t('studio.variantsTitle')}</h2>
	<p class="lead">{t('studio.variantsLead')}</p>
	<div class="variants">
		{#each variants as v, i (i)}
			<article class="variant">
				<p class="muted">{t('studio.variantNo', { n: i + 1 })}</p>
				<h3>{v.title}</h3>
				<p><span class="badge">{label('form', v.form)}</span></p>
				<p>{v.goal}</p>
				<ol>
					{#each v.phases as ph, j (j)}
						<li>{ph.name} <span class="muted">{t('studio.minutes', { n: ph.minutes })}</span></li>
					{/each}
				</ol>
				<button type="button" class="btn" onclick={() => onchoose(i)} disabled={busy}>{t('studio.choose')}</button>
			</article>
		{/each}
	</div>
</section>

<style>
	.variants { display: grid; grid-template-columns: repeat(auto-fit, minmax(240px, 1fr)); gap: 1rem; }
	.variant {
		display: flex; flex-direction: column; gap: 0.35rem; min-width: 0; overflow-wrap: anywhere;
		border: 1px solid var(--border); border-radius: var(--radius); padding: 1rem;
	}
	.variant p, .variant h3 { margin: 0; }
	h3 { font-size: 1.05rem; }
	ol { margin: 0.25rem 0 0.5rem; padding-left: 1.25rem; flex: 1; }
	.variant .btn { align-self: flex-start; }
</style>
